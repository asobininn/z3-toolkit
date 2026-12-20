use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Error, Expr, Fields, Ident, LitStr, Path, Result, Type, parse_quote};

pub fn encodable(input: DeriveInput) -> Result<TokenStream> {
    if !input.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &input.generics,
            "`derive(Encodable)` does not support types with type arguments",
        ));
    }
    let name = &input.ident;
    let Attrs { count, krate } = attrs(&input)?;
    let body = match &input.data {
        Data::Struct(data) if is_number_newtype(&data.fields) => newtype(&data.fields, count),
        _ if count.is_some() => {
            return Err(Error::new_spanned(
                name,
                "`#[encodable(count = ..)]` should only be applied to newtypes (a single integer) representing numbers",
            ));
        }
        Data::Struct(data) => product(
            &[Variant {
                path: quote!(Self),
                fields: &data.fields,
            }],
            &krate,
        ),
        Data::Enum(data) => {
            let variants: Vec<Variant> = data
                .variants
                .iter()
                .map(|v| {
                    let ident = &v.ident;
                    Variant {
                        path: quote!(Self::#ident),
                        fields: &v.fields,
                    }
                })
                .collect();
            if variants.is_empty() {
                return Err(Error::new_spanned(
                    name,
                    "Can't use `derive(Encodable)` on an enum with no elements",
                ));
            }
            product(&variants, &krate)
        }
        Data::Union(_) => {
            return Err(Error::new_spanned(
                name,
                "Can't use `derive(Encodable)` on `union`",
            ));
        }
    };
    Ok(quote! {
        impl #krate::Encodable for #name {
            #body
        }
    })
}

struct Attrs {
    count: Option<Expr>,
    krate: Path,
}

/// `#[encodable(count = N )` and `#[encodable(crate = "path")`
fn attrs(input: &DeriveInput) -> Result<Attrs> {
    let mut count = None;
    let mut krate: Path = parse_quote!(::z3_toolkit);
    for attr in input
        .attrs
        .iter()
        .filter(|a| a.path().is_ident("encodable"))
    {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("count") {
                count = Some(meta.value()?.parse()?);
                Ok(())
            }else if meta.path.is_ident("crate") {
                let path: LitStr = meta.value()?.parse()?;
                krate = path.parse()?;
                Ok(())
            } else {
                Err(meta.error("Only `count = number` and `crate = “path”` can be used (the range is specified using domain values)."))
            }
        })?;
    }
    Ok(Attrs { count, krate })
}

/// フィールドが整数の型1つだけのstruct
fn is_number_newtype(fields: &Fields) -> bool {
    let ints = [
        "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
    ];
    fields.len() == 1
        && matches!(&fields.iter().next().unwrap().ty, Type::Path(p) 
            if p.qself.is_none() && p.path.get_ident().is_some_and(|id| ints.contains(&id.to_string().as_str())))
}

/// 中の整数の型が usize のすべての値を表せるか
fn covers_usize(fields: &Fields) -> bool {
    matches!(&fields.iter().next().unwrap().ty, Type::Path(p)
        if p.path.get_ident().is_some_and(|id| ["usize", "u64", "u128"].contains(&id.to_string().as_str())))
}

/// 番号の newtype. 中の整数をそのまま番号にする
fn newtype(fields: &Fields, count: Option<Expr>) -> TokenStream {
    let (get, make) = match fields {
        Fields::Named(named) => {
            let field = named.named[0].ident.as_ref().unwrap();
            (
                quote!(self.#field),
                quote!(Self { #field: ::core::convert::TryInto::try_into(n).ok()?}),
            )
        }
        _ => (
            quote!(self.0),
            quote!(Self(::core::convert::TryInto::try_into(n).ok()?)),
        ),
    };
    let (count_fn, guard) = match count {
        Some(count) => (
            quote! {
                fn count() -> ::core::option::Option<usize> {
                    ::core::option::Option::Some((#count) as usize)
                }
            },
            quote! {
                if n >= (#count) as usize {
                    return ::core::option::Option::None;
                }
            },
        ),
        None if covers_usize(fields) => (
            quote! {
                fn surjective() -> bool {
                    true
                }
            },
            TokenStream::new(),
        ),
        None => (TokenStream::new(), TokenStream::new()),
    };
    quote! {
        fn encode(self) -> usize {
            ::core::convert::TryInto::try_into(#get).expect("The number is 0 or greater")
        }
        fn decode(n: usize) -> ::core::option::Option<Self> {
            #guard
            ::core::option::Option::Some(#make)
        }
        #count_fn
    }
}

struct Variant<'a> {
    path: TokenStream,
    fields: &'a Fields,
}

fn product(variants: &[Variant], krate: &Path) -> TokenStream {
    let enc = quote!(#krate::Encodable);
    let k_total = variants.len();
    let mut variant_counts = Vec::new();
    let mut dense_encode = Vec::new();
    let mut dense_decode = Vec::new();
    let mut open_encode = Vec::new();
    let mut open_decode = Vec::new();
    let mut variant_onto = Vec::new();

    for (k, variant) in variants.iter().enumerate() {
        let types: Vec<&Type> = variant.fields.iter().map(|f| &f.ty).collect();
        let vars: Vec<Ident> = (0..types.len())
            .map(|i| format_ident!("__f{}", i))
            .collect();
        let pattern = construct(variant, &vars);
        // 個数
        variant_counts.push(quote!({
            let mut __c = 1usize;
            #( __c *= <#types as #enc>::count()?; )*;
            __c
        }));
        // 開いた符号化での全射
        variant_onto.push(if types.is_empty() {
            quote!(false)
        } else {
            quote!((true #( && <#types as #enc>::count().is_none() && <#types as #enc>::surjective() )* ))
        });
        // 密な連番
        let dense_count = quote!(1usize #(* <#types as #enc>::count().unwrap())*);
        dense_encode.push(quote! {
            if let #pattern = self {
                let mut __i = 0usize;
                #( __i = __i * <#types as #enc>::count().unwrap() + <#types as #enc>::encode(#vars); )*
                return __off + __i;
            }
            __off += #dense_count;
        });
        let rev_types: Vec<&&Type> = types.iter().rev().collect();
        let rev_vars: Vec<&Ident> = vars.iter().rev().collect();
        dense_decode.push(quote! {
            let __c = #dense_count;
            if __i < __c {
                #(
                    let __r = <#rev_types as #enc>::count().unwrap();
                    let #rev_vars = <#rev_types as #enc>::decode(__i % __r)?;
                    __i /= __r;
                )*
                return ::core::option::Option::Some(#pattern);
            }
            __i -= __c;
        });
        // 個数を使わない単射 / open: k + K ⬝ π(...)
        let payload = match vars.as_slice() {
            [] => quote!(0usize),
            [first, rest @ ..] => {
                quote!({
                    let mut __p = <_ as #enc>::encode(#first);
                    #( __p = #krate::__private::pair(__p, <_ as #enc>::encode(#rest)); )*
                    __p
                })
            }
        };
        let code = if k_total == 1 {
            payload.clone()
        } else {
            quote!(#k + #k_total * #payload)
        };
        open_encode.push(quote! {
            if let #pattern = self {
                return #code;
            }
        });
        let unfold = match vars.as_slice() {
            [] => quote!(if __p != 0 {
                return ::core::option::Option::None;
            }),
            [first, rest @ ..] => {
                let rest_rev: Vec<&Ident> = rest.iter().rev().collect();
                let first_ty = types[0];
                let rest_types_rev: Vec<&&Type> = types[1..].iter().rev().collect();
                quote! {
                    #(
                        let (__q, __e) = #krate::__private::unpair(__p);
                        __p = __q;
                        let #rest_rev = <#rest_types_rev as #enc>::decode(__e)?;
                    )*
                    let #first = <#first_ty as #enc>::decode(__p)?;
                }
            }
        };
        open_decode.push(quote! {
            if __k == #k {
                #unfold
                return ::core::option::Option::Some(#pattern);
            }
        });
    }
    // 腕が1つ(struct)なら k = 0、番号は π(...)
    let split = if k_total == 1 {
        quote!((0usize, n))
    } else {
        quote!((n % #k_total, n / #k_total))
    };
    let allow = quote!(#[allow(unused_mut, unused_assignments, unused_variables, irrefutable_let_patterns)]);
    quote! {
        fn count() -> ::core::option::Option<usize> {
            ::core::option::Option::Some(0usize #(+ #variant_counts)*)
        }
        fn surjective() -> bool {
            <Self as #enc>::count().is_some() || (true #( && #variant_onto )*)
        }
        #allow
        fn encode(self) -> usize {
            if <Self as #enc>::count().is_some() {
                let mut __off = 0usize;
                #(#dense_encode)*
            } else {
                #(#open_encode)*
            }
            ::core::unreachable!()
        }
        #allow
        fn decode(n: usize) -> ::core::option::Option<Self> {
            if <Self as #enc>::count().is_some() {
                let mut __i = n;
                #(#dense_decode)*
                ::core::option::Option::None
            } else {
                let (__k, mut __p) = #split;
                #(#open_decode)*
                ::core::option::Option::None
            }
        }
    }
}

fn construct(variant: &Variant, vars: &[Ident]) -> TokenStream {
    let path = &variant.path;
    match variant.fields {
        Fields::Named(named) => {
            let names = named.named.iter().map(|f| f.ident.as_ref().unwrap());
            quote!(#path { #(#names: #vars),* })
        }
        Fields::Unnamed(_) => quote!(#path(#(#vars),*)),
        Fields::Unit => quote!(#path),
    }
}
