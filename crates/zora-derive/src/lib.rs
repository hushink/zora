//! Derive macros for zora command-line applications.
//!
//! `#[derive(ZoraParser)]` builds command metadata for a struct, and
//! `#[derive(ZoraSubcommand)]` attaches an enum's variants as subcommands.
//! Doc comments become `about`/`long_about`/help text unless explicit
//! `#[zora(...)]` attributes override them. Actions can be attached with
//! `#[zora(action = "path")]` or `#[zora(action_async = "path")]` (with zora's
//! `async` feature), as can async lifecycle hooks such as
//! `pre_run_async = "path"`, or handlers can be attached manually after the
//! metadata is built. Unsupported field types can supply a parser expression
//! with `#[zora(value_parser = "zora::ValueParser::from_str::<T>()")]`.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::{
    Attribute, Data, DeriveInput, Field, Fields, FieldsNamed, LitChar, LitStr, Type, Variant,
    parse_macro_input,
};

/// Derives a `command()` constructor for a root command struct.
#[proc_macro_derive(ZoraParser, attributes(zora))]
pub fn zora_parser(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_parser(&input)
        .unwrap_or_else(|error| error.to_compile_error())
        .into()
}

/// Derives an `attach()` method that adds an enum's variants as subcommands.
#[proc_macro_derive(ZoraSubcommand, attributes(zora))]
pub fn zora_subcommand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_subcommand(&input)
        .unwrap_or_else(|error| error.to_compile_error())
        .into()
}

#[derive(Default)]
struct CommandAttrs {
    name: Option<String>,
    about: Option<String>,
    long_about: Option<String>,
    before_help: Option<String>,
    after_help: Option<String>,
    version: Option<String>,
    version_template: Option<String>,
    bin_name: Option<String>,
    default_subcommand: Option<String>,
    aliases: Vec<String>,
    hidden: bool,
    deprecated: Option<String>,
    disable_flag_parsing: bool,
    allow_unknown_flags: bool,
    ignore_unknown_flags: bool,
    allow_external_subcommands: bool,
    traverse_children: bool,
    normalize_flag_names: bool,
    error_prefix: Option<String>,
    annotations: Vec<(String, String)>,
    action: Option<syn::Path>,
    action_async: Option<syn::Path>,
    persistent_pre_run_async: Option<syn::Path>,
    pre_run_async: Option<syn::Path>,
    post_run_async: Option<syn::Path>,
    persistent_post_run_async: Option<syn::Path>,
}

#[derive(Default)]
struct FieldAttrs {
    name: Option<String>,
    aliases: Vec<String>,
    value_name: Option<String>,
    short: Option<char>,
    help: Option<String>,
    positional: bool,
    global: bool,
    required: bool,
    require_equals: bool,
    allow_hyphen_values: bool,
    hide_default_value: bool,
    hide_env: bool,
    hide_possible_values: bool,
    hide_aliases: bool,
    hidden: bool,
    default: Option<String>,
    default_missing: Option<String>,
    env: Option<String>,
    value_delimiter: Option<char>,
    deprecated: Option<String>,
    overrides_with: Vec<String>,
    help_group: Option<String>,
    annotations: Vec<(String, String)>,
    value_parser: Option<syn::Expr>,
    possible_values: Vec<String>,
    subcommand: bool,
    flatten: bool,
    skip: bool,
}

enum Container {
    Plain,
    Option,
    Vec,
}

enum FieldSpec {
    Flag { expr: TokenStream2, global: bool },
    Positional { expr: TokenStream2 },
    Subcommand { ty: Type },
    Flatten { ty: Type },
}

fn expand_parser(input: &DeriveInput) -> syn::Result<TokenStream2> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "ZoraParser does not support generic structs",
        ));
    }

    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            input,
            "ZoraParser can only be derived for structs",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            &data.fields,
            "ZoraParser requires named fields",
        ));
    };

    let attrs = command_attrs(&input.attrs)?;
    let name = attrs
        .name
        .clone()
        .unwrap_or_else(|| kebab_case(&input.ident.to_string()));
    let expr = build_command_expr(&attrs, &name, fields)?;
    let flatten_expr = apply_fields_expr(quote!(command), fields)?;
    let ident = &input.ident;

    Ok(quote! {
        impl #ident {
            /// Builds the command metadata for this type.
            pub fn command() -> ::zora::Command {
                #expr
            }
        }

        impl ::zora::__private::Flatten for #ident {
            fn flatten_into(command: ::zora::Command) -> ::zora::Command {
                #flatten_expr
            }
        }
    })
}

fn expand_subcommand(input: &DeriveInput) -> syn::Result<TokenStream2> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "ZoraSubcommand does not support generic enums",
        ));
    }

    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            input,
            "ZoraSubcommand can only be derived for enums",
        ));
    };

    let mut commands = Vec::new();
    for variant in &data.variants {
        commands.push(variant_command(variant)?);
    }

    let ident = &input.ident;
    Ok(quote! {
        impl #ident {
            /// Attaches this enum's variants as subcommands.
            pub fn attach(command: ::zora::Command) -> ::zora::Command {
                command #(.subcommand(#commands))*
            }
        }
    })
}

fn variant_command(variant: &Variant) -> syn::Result<TokenStream2> {
    let attrs = command_attrs(&variant.attrs)?;
    let name = attrs
        .name
        .clone()
        .unwrap_or_else(|| kebab_case(&variant.ident.to_string()));

    match &variant.fields {
        Fields::Unit => Ok(base_command_expr(&attrs, &name)),
        Fields::Named(fields) => build_command_expr(&attrs, &name, fields),
        Fields::Unnamed(_) => Err(syn::Error::new_spanned(
            variant,
            "tuple variants are not supported by ZoraSubcommand",
        )),
    }
}

fn build_command_expr(
    attrs: &CommandAttrs,
    name: &str,
    fields: &FieldsNamed,
) -> syn::Result<TokenStream2> {
    apply_fields_expr(base_command_expr(attrs, name), fields)
}

fn apply_fields_expr(mut expr: TokenStream2, fields: &FieldsNamed) -> syn::Result<TokenStream2> {
    let mut subcommand_type = None;

    for field in &fields.named {
        let attrs = field_attrs(&field.attrs)?;
        if attrs.skip {
            continue;
        }
        match field_spec(field, attrs)? {
            FieldSpec::Flag { expr: flag, global } => {
                expr = if global {
                    quote!(#expr.persistent_flag(#flag))
                } else {
                    quote!(#expr.flag(#flag))
                };
            }
            FieldSpec::Positional { expr: positional } => {
                expr = quote!(#expr.positional(#positional));
            }
            FieldSpec::Subcommand { ty } => {
                if subcommand_type.is_some() {
                    return Err(syn::Error::new_spanned(
                        field,
                        "only one subcommand field is supported",
                    ));
                }
                subcommand_type = Some(ty);
            }
            FieldSpec::Flatten { ty } => {
                expr = quote!(<#ty as ::zora::__private::Flatten>::flatten_into(#expr));
            }
        }
    }

    if let Some(ty) = subcommand_type {
        expr = quote!(#ty::attach(#expr));
    }

    Ok(expr)
}

fn base_command_expr(attrs: &CommandAttrs, name: &str) -> TokenStream2 {
    let name_lit = LitStr::new(name, Span::call_site());
    let mut expr = quote!(::zora::Command::new(#name_lit));

    if let Some(about) = &attrs.about {
        let lit = LitStr::new(about, Span::call_site());
        expr = quote!(#expr.about(#lit));
    }
    if let Some(long_about) = &attrs.long_about {
        let lit = LitStr::new(long_about, Span::call_site());
        expr = quote!(#expr.long_about(#lit));
    }
    if let Some(before_help) = &attrs.before_help {
        let lit = LitStr::new(before_help, Span::call_site());
        expr = quote!(#expr.before_help(#lit));
    }
    if let Some(after_help) = &attrs.after_help {
        let lit = LitStr::new(after_help, Span::call_site());
        expr = quote!(#expr.after_help(#lit));
    }
    if let Some(version) = &attrs.version {
        let lit = LitStr::new(version, Span::call_site());
        expr = quote!(#expr.version(#lit));
    }
    if let Some(template) = &attrs.version_template {
        let lit = LitStr::new(template, Span::call_site());
        expr = quote!(#expr.version_template(#lit));
    }
    if let Some(bin_name) = &attrs.bin_name {
        let lit = LitStr::new(bin_name, Span::call_site());
        expr = quote!(#expr.bin_name(#lit));
    }
    if let Some(default) = &attrs.default_subcommand {
        let lit = LitStr::new(default, Span::call_site());
        expr = quote!(#expr.default_subcommand(#lit));
    }
    for alias in &attrs.aliases {
        let lit = LitStr::new(alias, Span::call_site());
        expr = quote!(#expr.alias(#lit));
    }
    if attrs.hidden {
        expr = quote!(#expr.hidden());
    }
    if let Some(message) = &attrs.deprecated {
        let lit = LitStr::new(message, Span::call_site());
        expr = quote!(#expr.deprecated(#lit));
    }
    if attrs.disable_flag_parsing {
        expr = quote!(#expr.disable_flag_parsing());
    }
    if attrs.allow_unknown_flags {
        expr = quote!(#expr.allow_unknown_flags());
    }
    if attrs.ignore_unknown_flags {
        expr = quote!(#expr.ignore_unknown_flags());
    }
    if attrs.normalize_flag_names {
        expr = quote!(#expr.enable_flag_normalization());
    }
    if attrs.allow_external_subcommands {
        expr = quote!(#expr.allow_external_subcommands());
    }
    if attrs.traverse_children {
        expr = quote!(#expr.traverse_children());
    }
    if let Some(prefix) = &attrs.error_prefix {
        let lit = LitStr::new(prefix, Span::call_site());
        expr = quote!(#expr.error_prefix(#lit));
    }
    for (key, value) in &attrs.annotations {
        let key = LitStr::new(key, Span::call_site());
        let value = LitStr::new(value, Span::call_site());
        expr = quote!(#expr.annotation(#key, #value));
    }
    if let Some(action) = &attrs.action {
        expr = quote!(#expr.action(#action));
    }
    if let Some(action) = &attrs.action_async {
        expr = quote!(#expr.action_async(#action));
    }
    if let Some(hook) = &attrs.persistent_pre_run_async {
        expr = quote!(#expr.persistent_pre_run_async(#hook));
    }
    if let Some(hook) = &attrs.pre_run_async {
        expr = quote!(#expr.pre_run_async(#hook));
    }
    if let Some(hook) = &attrs.post_run_async {
        expr = quote!(#expr.post_run_async(#hook));
    }
    if let Some(hook) = &attrs.persistent_post_run_async {
        expr = quote!(#expr.persistent_post_run_async(#hook));
    }

    expr
}

fn field_spec(field: &Field, attrs: FieldAttrs) -> syn::Result<FieldSpec> {
    let ident = field
        .ident
        .as_ref()
        .ok_or_else(|| syn::Error::new_spanned(field, "zora derive requires named fields"))?;
    let default_name = attrs
        .name
        .clone()
        .unwrap_or_else(|| ident.to_string().replace('_', "-"));

    if attrs.flatten {
        if attrs.name.is_some()
            || attrs.positional
            || attrs.subcommand
            || attrs.global
            || attrs.short.is_some()
            || attrs.help.is_some()
            || attrs.default.is_some()
            || attrs.default_missing.is_some()
            || attrs.env.is_some()
            || attrs.value_delimiter.is_some()
            || attrs.deprecated.is_some()
            || attrs.required
            || attrs.require_equals
            || attrs.allow_hyphen_values
            || attrs.hide_default_value
            || attrs.hide_env
            || attrs.hide_possible_values
            || attrs.hide_aliases
            || attrs.hidden
            || attrs.value_name.is_some()
            || attrs.value_parser.is_some()
            || !attrs.overrides_with.is_empty()
            || attrs.help_group.is_some()
            || !attrs.aliases.is_empty()
            || !attrs.annotations.is_empty()
            || !attrs.possible_values.is_empty()
        {
            return Err(syn::Error::new_spanned(
                field,
                "flatten fields cannot have other zora attributes",
            ));
        }
        let (container, _) = container(&field.ty)?;
        if !matches!(container, Container::Plain) {
            return Err(syn::Error::new_spanned(
                field,
                "flatten fields must use a plain struct type",
            ));
        }
        return Ok(FieldSpec::Flatten {
            ty: field.ty.clone(),
        });
    }

    if attrs.subcommand {
        if attrs.positional
            || attrs.global
            || attrs.short.is_some()
            || attrs.help.is_some()
            || attrs.default.is_some()
            || attrs.default_missing.is_some()
            || attrs.required
            || attrs.require_equals
            || attrs.allow_hyphen_values
            || attrs.hide_default_value
            || attrs.hide_env
            || attrs.hide_possible_values
            || attrs.hide_aliases
            || attrs.hidden
            || !attrs.overrides_with.is_empty()
            || attrs.env.is_some()
            || attrs.value_delimiter.is_some()
            || attrs.deprecated.is_some()
            || attrs.value_name.is_some()
            || attrs.value_parser.is_some()
            || attrs.help_group.is_some()
            || !attrs.aliases.is_empty()
            || !attrs.annotations.is_empty()
            || !attrs.possible_values.is_empty()
        {
            return Err(syn::Error::new_spanned(
                field,
                "subcommand fields cannot have flag or positional attributes",
            ));
        }
        let (container, _) = container(&field.ty)?;
        if !matches!(container, Container::Plain) {
            return Err(syn::Error::new_spanned(
                field,
                "subcommand fields must use a plain type",
            ));
        }
        return Ok(FieldSpec::Subcommand {
            ty: field.ty.clone(),
        });
    }

    if attrs.positional {
        if attrs.short.is_some()
            || attrs.global
            || attrs.default.is_some()
            || attrs.default_missing.is_some()
            || attrs.hidden
            || attrs.env.is_some()
            || attrs.value_delimiter.is_some()
            || attrs.deprecated.is_some()
            || attrs.value_name.is_some()
            || attrs.value_parser.is_some()
            || attrs.require_equals
            || attrs.hide_default_value
            || attrs.hide_env
            || attrs.hide_possible_values
            || attrs.hide_aliases
            || !attrs.overrides_with.is_empty()
            || attrs.help_group.is_some()
            || !attrs.aliases.is_empty()
            || !attrs.annotations.is_empty()
        {
            return Err(syn::Error::new_spanned(
                field,
                "short, global, default, default_missing, hidden, env, value_delimiter, deprecated, value_name, value_parser, help_group, alias, and annotation are not supported on positional arguments",
            ));
        }
        let (container, _) = container(&field.ty)?;
        let name_lit = LitStr::new(&default_name, Span::call_site());
        let mut expr = quote!(::zora::Positional::new(#name_lit));
        match container {
            Container::Option => expr = quote!(#expr.optional()),
            Container::Vec => expr = quote!(#expr.num_args(0..)),
            Container::Plain => {}
        }
        if attrs.required {
            expr = quote!(#expr.required());
        }
        if attrs.allow_hyphen_values {
            expr = quote!(#expr.allow_hyphen_values());
        }
        if let Some(help) = &attrs.help {
            let lit = LitStr::new(help, Span::call_site());
            expr = quote!(#expr.help(#lit));
        }
        if !attrs.possible_values.is_empty() {
            let values = attrs
                .possible_values
                .iter()
                .map(|value| LitStr::new(value, Span::call_site()));
            expr = quote!(#expr.possible_values([#(#values),*]));
        }
        return Ok(FieldSpec::Positional { expr });
    }

    if attrs.allow_hyphen_values {
        return Err(syn::Error::new_spanned(
            field,
            "allow_hyphen_values is only supported on positional arguments",
        ));
    }

    let (container, inner) = container(&field.ty)?;
    let parser = match &attrs.value_parser {
        Some(expression) => quote!(#expression),
        None => parser_for(inner)?,
    };
    let name_lit = LitStr::new(&default_name, Span::call_site());
    let mut expr = quote!(::zora::Flag::new(#name_lit, #parser));

    if let Some(short) = attrs.short {
        expr = quote!(#expr.short(#short));
    }
    for alias in &attrs.aliases {
        let lit = LitStr::new(alias, Span::call_site());
        expr = quote!(#expr.alias(#lit));
    }
    if let Some(value_name) = &attrs.value_name {
        let lit = LitStr::new(value_name, Span::call_site());
        expr = quote!(#expr.value_name(#lit));
    }
    if let Some(help) = &attrs.help {
        let lit = LitStr::new(help, Span::call_site());
        expr = quote!(#expr.help(#lit));
    }
    if let Some(group) = &attrs.help_group {
        let lit = LitStr::new(group, Span::call_site());
        expr = quote!(#expr.help_group(#lit));
    }
    if matches!(container, Container::Vec) {
        expr = quote!(#expr.multiple());
    }
    if attrs.required {
        expr = quote!(#expr.required());
    }
    if attrs.require_equals {
        expr = quote!(#expr.require_equals());
    }
    if let Some(default) = &attrs.default {
        let lit = LitStr::new(default, Span::call_site());
        expr = quote!(#expr.default_value(#lit));
    }
    if let Some(missing) = &attrs.default_missing {
        let lit = LitStr::new(missing, Span::call_site());
        expr = quote!(#expr.default_missing_value(#lit));
    }
    if let Some(env) = &attrs.env {
        let lit = LitStr::new(env, Span::call_site());
        expr = quote!(#expr.env(#lit));
    }
    if let Some(delimiter) = attrs.value_delimiter {
        expr = quote!(#expr.value_delimiter(#delimiter));
    }
    if let Some(message) = &attrs.deprecated {
        let lit = LitStr::new(message, Span::call_site());
        expr = quote!(#expr.deprecated(#lit));
    }
    if attrs.hidden {
        expr = quote!(#expr.hidden());
    }
    if attrs.hide_default_value {
        expr = quote!(#expr.hide_default_value());
    }
    if attrs.hide_env {
        expr = quote!(#expr.hide_env());
    }
    if attrs.hide_possible_values {
        expr = quote!(#expr.hide_possible_values());
    }
    if attrs.hide_aliases {
        expr = quote!(#expr.hide_aliases());
    }
    for target in &attrs.overrides_with {
        let lit = LitStr::new(target, Span::call_site());
        expr = quote!(#expr.overrides_with(#lit));
    }
    for (key, value) in &attrs.annotations {
        let key = LitStr::new(key, Span::call_site());
        let value = LitStr::new(value, Span::call_site());
        expr = quote!(#expr.annotation(#key, #value));
    }
    if !attrs.possible_values.is_empty() {
        let values = attrs
            .possible_values
            .iter()
            .map(|value| LitStr::new(value, Span::call_site()));
        expr = quote!(#expr.possible_values([#(#values),*]));
    }

    Ok(FieldSpec::Flag {
        expr,
        global: attrs.global,
    })
}

fn container(ty: &Type) -> syn::Result<(Container, &Type)> {
    let Type::Path(type_path) = ty else {
        return Ok((Container::Plain, ty));
    };
    let Some(segment) = type_path.path.segments.last() else {
        return Ok((Container::Plain, ty));
    };

    let container = match segment.ident.to_string().as_str() {
        "Option" => Container::Option,
        "Vec" => Container::Vec,
        _ => return Ok((Container::Plain, ty)),
    };

    let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return Err(syn::Error::new_spanned(
            ty,
            "expected a type argument for Option or Vec",
        ));
    };
    let mut types = arguments.args.iter().filter_map(|argument| match argument {
        syn::GenericArgument::Type(inner) => Some(inner),
        _ => None,
    });
    let Some(inner) = types.next() else {
        return Err(syn::Error::new_spanned(
            ty,
            "expected a type argument for Option or Vec",
        ));
    };
    if types.next().is_some() {
        return Err(syn::Error::new_spanned(
            ty,
            "Option and Vec with multiple type arguments are not supported",
        ));
    }

    Ok((container, inner))
}

fn parser_for(ty: &Type) -> syn::Result<TokenStream2> {
    let Type::Path(type_path) = ty else {
        return Err(syn::Error::new_spanned(
            ty,
            "unsupported zora field type; use a primitive, String, OsString, or PathBuf",
        ));
    };
    let Some(segment) = type_path.path.segments.last() else {
        return Err(syn::Error::new_spanned(ty, "unsupported zora field type"));
    };

    let parser = match segment.ident.to_string().as_str() {
        "bool" => quote!(::zora::ValueParser::bool()),
        "char" => quote!(::zora::ValueParser::char()),
        "String" => quote!(::zora::ValueParser::string()),
        "OsString" => quote!(::zora::ValueParser::os_string()),
        "PathBuf" => quote!(::zora::ValueParser::path()),
        "u8" => quote!(::zora::ValueParser::u8()),
        "u16" => quote!(::zora::ValueParser::u16()),
        "u32" => quote!(::zora::ValueParser::u32()),
        "u64" => quote!(::zora::ValueParser::u64()),
        "u128" => quote!(::zora::ValueParser::u128()),
        "usize" => quote!(::zora::ValueParser::usize()),
        "i8" => quote!(::zora::ValueParser::i8()),
        "i16" => quote!(::zora::ValueParser::i16()),
        "i32" => quote!(::zora::ValueParser::i32()),
        "i64" => quote!(::zora::ValueParser::i64()),
        "i128" => quote!(::zora::ValueParser::i128()),
        "isize" => quote!(::zora::ValueParser::isize()),
        "f32" => quote!(::zora::ValueParser::f32()),
        "f64" => quote!(::zora::ValueParser::f64()),
        "Duration" => quote!(::zora::ValueParser::duration()),
        "IpAddr" => quote!(::zora::ValueParser::ip_addr()),
        "Ipv4Addr" => quote!(::zora::ValueParser::ipv4_addr()),
        "Ipv6Addr" => quote!(::zora::ValueParser::ipv6_addr()),
        "SocketAddr" => quote!(::zora::ValueParser::socket_addr()),
        "NonZeroU8" => quote!(::zora::ValueParser::nonzero_u8()),
        "NonZeroU16" => quote!(::zora::ValueParser::nonzero_u16()),
        "NonZeroU32" => quote!(::zora::ValueParser::nonzero_u32()),
        "NonZeroU64" => quote!(::zora::ValueParser::nonzero_u64()),
        "NonZeroU128" => quote!(::zora::ValueParser::nonzero_u128()),
        "NonZeroUsize" => quote!(::zora::ValueParser::nonzero_usize()),
        "NonZeroI8" => quote!(::zora::ValueParser::nonzero_i8()),
        "NonZeroI16" => quote!(::zora::ValueParser::nonzero_i16()),
        "NonZeroI32" => quote!(::zora::ValueParser::nonzero_i32()),
        "NonZeroI64" => quote!(::zora::ValueParser::nonzero_i64()),
        "NonZeroI128" => quote!(::zora::ValueParser::nonzero_i128()),
        "NonZeroIsize" => quote!(::zora::ValueParser::nonzero_isize()),
        other => {
            return Err(syn::Error::new_spanned(
                ty,
                format!(
                    "unsupported zora field type `{other}`; expected bool, char, String, OsString, PathBuf, Duration, IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, NonZero*, or a numeric type"
                ),
            ));
        }
    };

    Ok(parser)
}

fn command_attrs(attrs: &[Attribute]) -> syn::Result<CommandAttrs> {
    let mut parsed = CommandAttrs::default();
    for attr in attrs {
        if !attr.path().is_ident("zora") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("name") {
                parsed.name = Some(string_value(&meta)?);
            } else if meta.path.is_ident("about") {
                parsed.about = Some(string_value(&meta)?);
            } else if meta.path.is_ident("long_about") {
                parsed.long_about = Some(string_value(&meta)?);
            } else if meta.path.is_ident("before_help") {
                parsed.before_help = Some(string_value(&meta)?);
            } else if meta.path.is_ident("after_help") {
                parsed.after_help = Some(string_value(&meta)?);
            } else if meta.path.is_ident("version") {
                parsed.version = Some(string_value(&meta)?);
            } else if meta.path.is_ident("version_template") {
                parsed.version_template = Some(string_value(&meta)?);
            } else if meta.path.is_ident("bin_name") {
                parsed.bin_name = Some(string_value(&meta)?);
            } else if meta.path.is_ident("default_subcommand") {
                parsed.default_subcommand = Some(string_value(&meta)?);
            } else if meta.path.is_ident("alias") {
                parsed.aliases.push(string_value(&meta)?);
            } else if meta.path.is_ident("hidden") {
                parsed.hidden = true;
            } else if meta.path.is_ident("deprecated") {
                parsed.deprecated = Some(string_value(&meta)?);
            } else if meta.path.is_ident("disable_flag_parsing") {
                parsed.disable_flag_parsing = true;
            } else if meta.path.is_ident("allow_unknown_flags") {
                parsed.allow_unknown_flags = true;
            } else if meta.path.is_ident("ignore_unknown_flags") {
                parsed.ignore_unknown_flags = true;
            } else if meta.path.is_ident("normalize_flag_names") {
                parsed.normalize_flag_names = true;
            } else if meta.path.is_ident("allow_external_subcommands") {
                parsed.allow_external_subcommands = true;
            } else if meta.path.is_ident("traverse_children") {
                parsed.traverse_children = true;
            } else if meta.path.is_ident("error_prefix") {
                parsed.error_prefix = Some(string_value(&meta)?);
            } else if meta.path.is_ident("annotation") {
                parsed.annotations.push(annotation_value(&meta)?);
            } else if meta.path.is_ident("action") {
                let value = string_value(&meta)?;
                parsed.action =
                    Some(syn::parse_str::<syn::Path>(&value).map_err(|error| meta.error(error))?);
            } else if meta.path.is_ident("action_async") {
                parsed.action_async = Some(path_value(&meta)?);
            } else if meta.path.is_ident("persistent_pre_run_async") {
                parsed.persistent_pre_run_async = Some(path_value(&meta)?);
            } else if meta.path.is_ident("pre_run_async") {
                parsed.pre_run_async = Some(path_value(&meta)?);
            } else if meta.path.is_ident("post_run_async") {
                parsed.post_run_async = Some(path_value(&meta)?);
            } else if meta.path.is_ident("persistent_post_run_async") {
                parsed.persistent_post_run_async = Some(path_value(&meta)?);
            } else {
                return Err(meta.error("unsupported zora command attribute"));
            }
            Ok(())
        })?;
    }

    if parsed.about.is_none()
        && parsed.long_about.is_none()
        && let Some(doc) = doc_comment(attrs)
    {
        let mut lines = doc.lines();
        parsed.about = lines.next().map(str::to_owned);
        if doc.lines().count() > 1 {
            parsed.long_about = Some(doc);
        }
    }

    Ok(parsed)
}

fn field_attrs(attrs: &[Attribute]) -> syn::Result<FieldAttrs> {
    let mut parsed = FieldAttrs::default();
    for attr in attrs {
        if !attr.path().is_ident("zora") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("name") {
                parsed.name = Some(string_value(&meta)?);
            } else if meta.path.is_ident("alias") {
                parsed.aliases.push(string_value(&meta)?);
            } else if meta.path.is_ident("short") {
                let value: LitChar = meta.value()?.parse()?;
                parsed.short = Some(value.value());
            } else if meta.path.is_ident("value_name") {
                parsed.value_name = Some(string_value(&meta)?);
            } else if meta.path.is_ident("help") {
                parsed.help = Some(string_value(&meta)?);
            } else if meta.path.is_ident("default") {
                parsed.default = Some(string_value(&meta)?);
            } else if meta.path.is_ident("default_missing") {
                parsed.default_missing = Some(string_value(&meta)?);
            } else if meta.path.is_ident("env") {
                parsed.env = Some(string_value(&meta)?);
            } else if meta.path.is_ident("value_delimiter") {
                let value: LitChar = meta.value()?.parse()?;
                parsed.value_delimiter = Some(value.value());
            } else if meta.path.is_ident("deprecated") {
                parsed.deprecated = Some(string_value(&meta)?);
            } else if meta.path.is_ident("overrides_with") {
                let value = string_value(&meta)?;
                parsed.overrides_with.extend(
                    value
                        .split(',')
                        .map(str::trim)
                        .filter(|target| !target.is_empty())
                        .map(str::to_owned),
                );
            } else if meta.path.is_ident("help_group") {
                parsed.help_group = Some(string_value(&meta)?);
            } else if meta.path.is_ident("annotation") {
                parsed.annotations.push(annotation_value(&meta)?);
            } else if meta.path.is_ident("flatten") {
                parsed.flatten = true;
            } else if meta.path.is_ident("value_parser") {
                let value = string_value(&meta)?;
                parsed.value_parser =
                    Some(syn::parse_str::<syn::Expr>(&value).map_err(|error| meta.error(error))?);
            } else if meta.path.is_ident("positional") {
                parsed.positional = true;
            } else if meta.path.is_ident("global") {
                parsed.global = true;
            } else if meta.path.is_ident("required") {
                parsed.required = true;
            } else if meta.path.is_ident("require_equals") {
                parsed.require_equals = true;
            } else if meta.path.is_ident("allow_hyphen_values") {
                parsed.allow_hyphen_values = true;
            } else if meta.path.is_ident("hide_default_value") {
                parsed.hide_default_value = true;
            } else if meta.path.is_ident("hide_env") {
                parsed.hide_env = true;
            } else if meta.path.is_ident("hide_possible_values") {
                parsed.hide_possible_values = true;
            } else if meta.path.is_ident("hide_aliases") {
                parsed.hide_aliases = true;
            } else if meta.path.is_ident("hidden") {
                parsed.hidden = true;
            } else if meta.path.is_ident("possible_values") {
                let value = string_value(&meta)?;
                parsed.possible_values = value
                    .split(',')
                    .map(str::trim)
                    .filter(|entry| !entry.is_empty())
                    .map(str::to_owned)
                    .collect();
            } else if meta.path.is_ident("subcommand") {
                parsed.subcommand = true;
            } else if meta.path.is_ident("skip") {
                parsed.skip = true;
            } else {
                return Err(meta.error("unsupported zora field attribute"));
            }
            Ok(())
        })?;
    }

    if parsed.help.is_none() && !parsed.subcommand && !parsed.skip {
        parsed.help = doc_comment(attrs);
    }

    Ok(parsed)
}

fn doc_comment(attrs: &[Attribute]) -> Option<String> {
    let mut lines = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        let syn::Meta::NameValue(value) = &attr.meta else {
            continue;
        };
        let syn::Expr::Lit(expression) = &value.value else {
            continue;
        };
        let syn::Lit::Str(text) = &expression.lit else {
            continue;
        };
        let line = text.value().trim().to_owned();
        if !line.is_empty() {
            lines.push(line);
        }
    }

    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

fn string_value(meta: &ParseNestedMeta<'_>) -> syn::Result<String> {
    Ok(meta.value()?.parse::<LitStr>()?.value())
}

fn annotation_value(meta: &ParseNestedMeta<'_>) -> syn::Result<(String, String)> {
    let value = string_value(meta)?;
    let Some((key, value)) = value.split_once('=') else {
        return Err(meta.error("annotation must use \"key=value\""));
    };
    if key.is_empty() {
        return Err(meta.error("annotation key cannot be empty"));
    }
    Ok((key.to_owned(), value.to_owned()))
}

fn path_value(meta: &ParseNestedMeta<'_>) -> syn::Result<syn::Path> {
    let value = string_value(meta)?;
    syn::parse_str::<syn::Path>(&value).map_err(|error| meta.error(error))
}

fn kebab_case(ident: &str) -> String {
    let mut output = String::new();
    let mut previous_was_lower_or_digit = false;

    for (index, character) in ident.chars().enumerate() {
        if character == '_' {
            output.push('-');
            previous_was_lower_or_digit = false;
            continue;
        }

        if character.is_uppercase() {
            if index > 0 && previous_was_lower_or_digit {
                output.push('-');
            }
            output.extend(character.to_lowercase());
            previous_was_lower_or_digit = false;
        } else {
            output.push(character);
            previous_was_lower_or_digit = character.is_lowercase() || character.is_ascii_digit();
        }
    }

    output
}
