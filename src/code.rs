//! Polyglot Tree-sitter code structure extraction (`in function`, `symbol(...)`,
//! `lancet outline`, `lancet read --symbol`, `lancet refs`) across 27 languages.
//! Enabled by the default `ast` Cargo feature; compile with
//! `--no-default-features` for a small pure-Rust core binary.

#[derive(Debug, Clone)]
pub struct CodeSpan {
    pub name: Option<String>,
    pub kind: &'static str,
    /// Full node byte range (e.g., entire function definition).
    pub start: usize,
    pub end: usize,
    /// Identifier token byte range (lies on the declaration line).
    pub name_start: usize,
    pub name_end: usize,
}

/// What an identifier occurrence is, where the syntax alone can tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdRole {
    Plain,
    /// Rust `.name` / `name:` — a method or field of some type, never a free item.
    Member,
    /// The name of a Rust `fn` outside any `impl` / `trait`.
    FreeFn,
    /// Python `x.name`, JS/TS `x.name` / `{ name: … }`: an attribute, property or
    /// key — or a module's member, so never hidden, only labeled.
    Attr,
}

#[cfg(feature = "ast")]
mod imp {
    use super::{CodeSpan, IdRole};
    use std::cell::RefCell;
    use std::path::Path;
    use tree_sitter::{Language, Node, Parser, Tree};

    pub const ENABLED: bool = true;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Lang {
        Rust,
        Python,
        Js,
        Ts,
        Tsx,
        Go,
        C,
        Cpp,
        Zig,
        Java,
        CSharp,
        Kotlin,
        Scala,
        Swift,
        Ruby,
        Php,
        Bash,
        Lua,
        Hcl,
        Html,
        Css,
        Json,
        Yaml,
        Toml,
        Sql,
        Proto,
        Nix,
    }

    impl Lang {
        pub const ALL: [Lang; 27] = [
            Lang::Rust,
            Lang::Python,
            Lang::Js,
            Lang::Ts,
            Lang::Tsx,
            Lang::Go,
            Lang::C,
            Lang::Cpp,
            Lang::Zig,
            Lang::Java,
            Lang::CSharp,
            Lang::Kotlin,
            Lang::Scala,
            Lang::Swift,
            Lang::Ruby,
            Lang::Php,
            Lang::Bash,
            Lang::Lua,
            Lang::Hcl,
            Lang::Html,
            Lang::Css,
            Lang::Json,
            Lang::Yaml,
            Lang::Toml,
            Lang::Sql,
            Lang::Proto,
            Lang::Nix,
        ];

        pub fn spec(self) -> &'static LangSpec {
            &LANGS[self as usize]
        }

        /// A `--lang` word: a language name, an alias, or an extension.
        pub fn parse(s: &str) -> Option<Self> {
            let w = s.trim().to_ascii_lowercase();
            LANGS
                .iter()
                .find(|l| {
                    l.name == w || l.aliases.contains(&w.as_str()) || l.exts.contains(&w.as_str())
                })
                .map(|l| l.lang)
        }

        /// By extension; an extension two languages share (`.h`) goes to the first.
        pub fn from_path(path: &Path) -> Option<Self> {
            let ext = path.extension()?.to_str()?.to_ascii_lowercase();
            LANGS
                .iter()
                .find(|l| l.exts.contains(&ext.as_str()))
                .map(|l| l.lang)
        }

        pub fn name(self) -> &'static str {
            self.spec().name
        }

        pub fn extensions(self) -> &'static [&'static str] {
            self.spec().exts
        }

        pub fn language(self) -> Language {
            (self.spec().grammar)()
        }
    }

    /// Everything lancet knows about one language, in one place. Adding a language
    /// is one entry here (plus a `Lang` variant) and its tests.
    pub struct LangSpec {
        pub lang: Lang,
        pub name: &'static str,
        /// `--lang` words besides the name and the extensions.
        pub aliases: &'static [&'static str],
        pub exts: &'static [&'static str],
        pub grammar: fn() -> Language,
        /// Node kinds that are functions (enclosing names, `outline`, `--symbol`).
        pub functions: &'static [&'static str],
        /// Declaration node kind -> the symbol kind lancet reports.
        pub symbols: &'static [(&'static str, &'static str)],
        /// Node kinds whose symbol kind depends on more than the kind.
        pub symbol_if: Option<fn(Node<'_>) -> Option<&'static str>>,
        /// Code an AST pattern is wrapped in until it parses (tried in order).
        pub pattern_wrappers: &'static [(&'static str, &'static str)],
        /// The order to try instead when the pattern ends with `;`.
        pub pattern_wrappers_semi: Option<&'static [(&'static str, &'static str)]>,
        /// The scope rules `rename` and `refs` resolve names with, if modeled.
        pub(crate) scopes: Option<crate::scopes::Family>,
    }

    /// A JS/TS variable bound to a function is a function; any other top-level
    /// (or exported) `const` / `let` / `var` name is a const or variable.
    fn js_symbol(node: Node<'_>) -> Option<&'static str> {
        if node.kind() != "variable_declarator" {
            return None;
        }
        if node
            .child_by_field_name("value")
            .is_some_and(|v| matches!(v.kind(), "arrow_function" | "function_expression"))
        {
            return Some("function");
        }
        if !node
            .child_by_field_name("name")
            .is_some_and(|n| n.kind() == "identifier")
        {
            return None;
        }
        let decl = node.parent()?;
        let mut up = decl.parent()?;
        if up.kind() == "export_statement" {
            up = up.parent()?;
        }
        if up.kind() != "program" {
            return None;
        }
        let is_const = decl.child(0).is_some_and(|k| k.kind() == "const");
        Some(if is_const { "const" } else { "variable" })
    }

    /// A Go `const` / `var` at package level.
    fn go_symbol(node: Node<'_>) -> Option<&'static str> {
        let kind = match node.kind() {
            "const_spec" => "const",
            "var_spec" => "variable",
            _ => return None,
        };
        let mut up = node.parent()?;
        if matches!(up.kind(), "const_spec_list" | "var_spec_list") {
            up = up.parent()?;
        }
        (up.parent()?.kind() == "source_file").then_some(kind)
    }

    fn has_child_kind(node: Node<'_>, kinds: &[&str]) -> bool {
        let mut c = node.walk();
        let found = node.children(&mut c).any(|k| kinds.contains(&k.kind()));
        found
    }

    /// The keywords in `node`'s modifier list(s) (`static`, `final`, `const`...).
    fn modifier_kinds<'t>(node: Node<'t>) -> Vec<&'t str> {
        let mut c = node.walk();
        let mods: Vec<Node<'_>> = node
            .children(&mut c)
            .filter(|k| matches!(k.kind(), "modifiers" | "modifier"))
            .collect();
        let mut out = Vec::new();
        for m in mods {
            let mut c = m.walk();
            out.extend(m.children(&mut c).map(|k| k.kind()));
        }
        out
    }

    /// A Java `static final` field: a constant.
    fn java_symbol(node: Node<'_>) -> Option<&'static str> {
        if node.kind() != "field_declaration" {
            return None;
        }
        let m = modifier_kinds(node);
        (m.contains(&"static") && m.contains(&"final")).then_some("const")
    }

    /// A C# `const` or `static readonly` field: a constant.
    fn csharp_symbol(node: Node<'_>) -> Option<&'static str> {
        if node.kind() != "field_declaration" {
            return None;
        }
        let m = modifier_kinds(node);
        (m.contains(&"const") || (m.contains(&"static") && m.contains(&"readonly")))
            .then_some("const")
    }

    /// A Kotlin `val` / `var` / `const val` at file level or in an `object` /
    /// `companion object` (the static members of Kotlin).
    fn kotlin_symbol(node: Node<'_>) -> Option<&'static str> {
        let static_scope = |p: Node<'_>| {
            p.kind() == "source_file"
                || (p.kind() == "class_body"
                    && p.parent().is_some_and(|g| {
                        matches!(g.kind(), "object_declaration" | "companion_object")
                    }))
        };
        (node.kind() == "property_declaration" && node.parent().is_some_and(static_scope)).then(
            || {
                let is_const = node
                    .child(0)
                    .filter(|m| m.kind() == "modifiers")
                    .is_some_and(|m| has_child_kind(m, &["property_modifier"]));
                if is_const {
                    "const"
                } else {
                    "variable"
                }
            },
        )
    }

    /// A Swift `let` / `var` at file level, or a `static` / `class` one in a type.
    fn swift_symbol(node: Node<'_>) -> Option<&'static str> {
        if node.kind() != "property_declaration" {
            return None;
        }
        let file_level = node.parent().is_some_and(|p| p.kind() == "source_file");
        let is_static = || {
            let mut c = node.walk();
            let found = node
                .children(&mut c)
                .filter(|m| m.kind() == "modifiers")
                .flat_map(|m| {
                    let mut c = m.walk();
                    m.children(&mut c).collect::<Vec<_>>()
                })
                .filter(|m| m.kind() == "property_modifier")
                .any(|m| has_child_kind(m, &["static", "class"]));
            found
        };
        if !file_level && !is_static() {
            return None;
        }
        let mut c = node.walk();
        let is_let = node
            .children(&mut c)
            .find(|k| k.kind() == "value_binding_pattern")
            .and_then(|b| b.child(0))
            .is_some_and(|k| k.kind() == "let");
        Some(if is_let { "const" } else { "variable" })
    }

    /// A Ruby constant assigned at file level or in a class / module body.
    fn ruby_symbol(node: Node<'_>) -> Option<&'static str> {
        if node.kind() != "assignment"
            || !node
                .child_by_field_name("left")
                .is_some_and(|l| l.kind() == "constant")
        {
            return None;
        }
        let p = node.parent()?;
        let ok = p.kind() == "program"
            || (p.kind() == "body_statement"
                && p.parent()
                    .is_some_and(|g| matches!(g.kind(), "class" | "module")));
        ok.then_some("const")
    }

    /// A Lua global or file-level `local` (often the module table).
    fn lua_symbol(node: Node<'_>) -> Option<&'static str> {
        let p = node.parent()?;
        match node.kind() {
            "assignment_statement" if p.kind() == "chunk" => Some("variable"),
            "variable_declaration" if p.kind() == "chunk" => Some("variable"),
            _ => None,
        }
    }

    /// A Zig `const` / `var` outside any function body.
    fn zig_symbol(node: Node<'_>) -> Option<&'static str> {
        if node.kind() != "variable_declaration" {
            return None;
        }
        let mut cur = node.parent();
        while let Some(n) = cur {
            if n.kind() == "block" || n.kind() == "function_declaration" {
                return None;
            }
            cur = n.parent();
        }
        Some("const")
    }

    /// A PHP `const` (file level or in a class).
    fn php_symbol(node: Node<'_>) -> Option<&'static str> {
        (node.kind() == "const_element").then_some("const")
    }

    /// A Python name assigned at module level (`MAX_RETRIES = 3`, `T: int = 5`).
    fn py_symbol(node: Node<'_>) -> Option<&'static str> {
        (node.kind() == "assignment"
            && node
                .child_by_field_name("left")
                .is_some_and(|l| l.kind() == "identifier")
            && node
                .parent()
                .filter(|p| p.kind() == "expression_statement")
                .and_then(|p| p.parent())
                .is_some_and(|m| m.kind() == "module"))
        .then_some("variable")
    }

    /// A C/C++ struct, class, enum or union is declared where it has a body; a
    /// `#define` and a variable at file level are declarations too.
    fn c_symbol(node: Node<'_>) -> Option<&'static str> {
        // File level, also inside an include guard or another `#if`.
        let at_top = || {
            let mut p = node.parent();
            while let Some(n) = p {
                match n.kind() {
                    "translation_unit" => return true,
                    "preproc_ifdef" | "preproc_if" | "preproc_else" | "preproc_elif" => {
                        p = n.parent()
                    }
                    _ => return false,
                }
            }
            false
        };
        match node.kind() {
            // `#define FOO_H` (an include guard) carries no value: not worth listing.
            "preproc_def" if at_top() && node.child_by_field_name("value").is_some() => {
                return Some("macro")
            }
            "declaration" if at_top() => {
                // `int f(void);` declares a function, not a variable.
                let d = node.child_by_field_name("declarator")?;
                let d = if d.kind() == "init_declarator" {
                    d.child_by_field_name("declarator")?
                } else {
                    d
                };
                if d.kind() == "function_declarator" {
                    return None;
                }
                let mut c = node.walk();
                let is_const = node.children(&mut c).any(|k| {
                    k.kind() == "type_qualifier" && k.child(0).is_some_and(|q| q.kind() == "const")
                });
                return Some(if is_const { "const" } else { "variable" });
            }
            _ => {}
        }
        let kind = match node.kind() {
            "struct_specifier" => "struct",
            "class_specifier" => "class",
            "enum_specifier" => "enum",
            "union_specifier" => "union",
            _ => return None,
        };
        node.child_by_field_name("body").is_some().then_some(kind)
    }

    /// Top-level JSON keys.
    fn json_symbol(node: Node<'_>) -> Option<&'static str> {
        (node.kind() == "pair"
            && node
                .parent()
                .and_then(|p| p.parent())
                .is_some_and(|gp| gp.kind() == "document"))
        .then_some("key")
    }

    /// Top-level TOML keys (keys in tables belong to the table).
    fn toml_symbol(node: Node<'_>) -> Option<&'static str> {
        (node.kind() == "pair" && node.parent().is_some_and(|p| p.kind() == "document"))
            .then_some("key")
    }

    const NO_WRAP: &[(&str, &str)] = &[("", "")];
    const JS_FUNCTIONS: &[&str] = &[
        "function_declaration",
        "method_definition",
        "arrow_function",
    ];
    const JS_SYMBOLS: &[(&str, &str)] = &[
        ("function_declaration", "function"),
        ("method_definition", "method"),
        ("class_declaration", "class"),
        ("interface_declaration", "interface"),
        ("type_alias_declaration", "type"),
        ("enum_declaration", "enum"),
    ];
    const JS_WRAP: &[(&str, &str)] = &[
        ("", ""),
        ("const __lancet_wrap__ = (", ");"),
        ("class __LancetWrap__ { ", " }"),
    ];
    const C_SYMBOLS: &[(&str, &str)] = &[
        ("function_definition", "function"),
        ("namespace_definition", "namespace"),
        ("type_definition", "type"),
        ("alias_declaration", "type"),
    ];

    /// In `Lang` order (checked by a test).
    static LANGS: [LangSpec; 27] = [
        LangSpec {
            lang: Lang::Rust,
            name: "rust",
            aliases: &[],
            exts: &["rs"],
            grammar: || tree_sitter_rust::LANGUAGE.into(),
            functions: &["function_item"],
            symbols: &[
                ("function_item", "function"),
                ("struct_item", "struct"),
                ("enum_item", "enum"),
                ("trait_item", "trait"),
                ("type_item", "type"),
                ("const_item", "const"),
                ("static_item", "static"),
                ("mod_item", "mod"),
            ],
            symbol_if: None,
            pattern_wrappers: &[
                ("fn __lancet_wrap__() { let _ = ", "; }"),
                ("fn __lancet_wrap__() { ", " }"),
                ("", ""),
                ("impl __LancetWrap__ { ", " }"),
                ("type __LancetWrap__ = ", ";"),
            ],
            scopes: Some(crate::scopes::Family::Rust),
            pattern_wrappers_semi: Some(&[
                ("fn __lancet_wrap__() { ", " }"),
                ("fn __lancet_wrap__() { let _ = ", "; }"),
                ("", ""),
                ("impl __LancetWrap__ { ", " }"),
                ("type __LancetWrap__ = ", ";"),
            ]),
        },
        LangSpec {
            lang: Lang::Python,
            name: "python",
            aliases: &[],
            exts: &["py", "pyi"],
            grammar: || tree_sitter_python::LANGUAGE.into(),
            functions: &["function_definition"],
            symbols: &[
                ("function_definition", "function"),
                ("class_definition", "class"),
            ],
            symbol_if: Some(py_symbol),
            pattern_wrappers: NO_WRAP,
            scopes: Some(crate::scopes::Family::Python),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Js,
            name: "javascript",
            aliases: &[],
            exts: &["js", "mjs", "cjs", "jsx"],
            grammar: || tree_sitter_javascript::LANGUAGE.into(),
            functions: JS_FUNCTIONS,
            symbols: JS_SYMBOLS,
            symbol_if: Some(js_symbol),
            pattern_wrappers: JS_WRAP,
            scopes: Some(crate::scopes::Family::Js),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Ts,
            name: "typescript",
            aliases: &[],
            exts: &["ts", "mts", "cts"],
            grammar: || tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            functions: JS_FUNCTIONS,
            symbols: JS_SYMBOLS,
            symbol_if: Some(js_symbol),
            pattern_wrappers: JS_WRAP,
            scopes: Some(crate::scopes::Family::Js),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Tsx,
            name: "tsx",
            aliases: &[],
            exts: &["tsx"],
            grammar: || tree_sitter_typescript::LANGUAGE_TSX.into(),
            functions: JS_FUNCTIONS,
            symbols: JS_SYMBOLS,
            symbol_if: Some(js_symbol),
            pattern_wrappers: JS_WRAP,
            scopes: Some(crate::scopes::Family::Js),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Go,
            name: "go",
            aliases: &["golang"],
            exts: &["go"],
            grammar: || tree_sitter_go::LANGUAGE.into(),
            functions: &["function_declaration", "method_declaration"],
            symbols: &[
                ("function_declaration", "function"),
                ("method_declaration", "function"),
                ("type_spec", "type"),
            ],
            symbol_if: Some(go_symbol),
            pattern_wrappers: &[
                ("package p\nfunc __lancet_wrap__() { _ = ", " }"),
                ("package p\nfunc __lancet_wrap__() {\n", "\n}"),
                ("package p\n", ""),
                ("package p\ntype __LancetWrap__ ", ""),
            ],
            scopes: Some(crate::scopes::Family::Go),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::C,
            name: "c",
            aliases: &[],
            exts: &["c", "h"],
            grammar: || tree_sitter_c::LANGUAGE.into(),
            functions: &["function_definition"],
            symbols: C_SYMBOLS,
            symbol_if: Some(c_symbol),
            pattern_wrappers: &[
                ("void __lancet_wrap__(void) { int __lv = (", "); }"),
                ("void __lancet_wrap__(void) {\n", "\n}"),
                ("", ""),
            ],
            scopes: Some(crate::scopes::Family::C),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Cpp,
            name: "cpp",
            aliases: &["c++"],
            exts: &["cpp", "cc", "cxx", "hpp", "hh", "hxx", "h"],
            grammar: || tree_sitter_cpp::LANGUAGE.into(),
            functions: &["function_definition"],
            symbols: C_SYMBOLS,
            symbol_if: Some(c_symbol),
            pattern_wrappers: &[
                ("void __lancet_wrap__() { auto __lv = (", "); }"),
                ("void __lancet_wrap__() {\n", "\n}"),
                ("class __LancetWrap__ {\n", "\n};"),
                ("", ""),
            ],
            scopes: Some(crate::scopes::Family::C),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Zig,
            name: "zig",
            aliases: &[],
            exts: &["zig"],
            grammar: || tree_sitter_zig::LANGUAGE.into(),
            functions: &["function_declaration"],
            symbols: &[("function_declaration", "function")],
            symbol_if: Some(zig_symbol),
            pattern_wrappers: &[
                ("fn __lancet_wrap__() void { _ = ", "; }"),
                ("fn __lancet_wrap__() void {\n", "\n}"),
                ("", ""),
            ],
            scopes: Some(crate::scopes::Family::Zig),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Java,
            name: "java",
            aliases: &[],
            exts: &["java"],
            grammar: || tree_sitter_java::LANGUAGE.into(),
            functions: &["method_declaration", "constructor_declaration"],
            symbols: &[
                ("method_declaration", "method"),
                ("constructor_declaration", "method"),
                ("class_declaration", "class"),
                ("interface_declaration", "interface"),
                ("enum_declaration", "enum"),
                ("record_declaration", "record"),
            ],
            symbol_if: Some(java_symbol),
            pattern_wrappers: &[
                ("class __LW { Object __lf() { return (", "); } }"),
                ("class __LW { void __lf() {\n", "\n} }"),
                ("class __LW {\n", "\n}"),
                ("", ""),
            ],
            scopes: Some(crate::scopes::Family::Java),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::CSharp,
            name: "csharp",
            aliases: &["c#"],
            exts: &["cs"],
            grammar: || tree_sitter_c_sharp::LANGUAGE.into(),
            functions: &[
                "method_declaration",
                "constructor_declaration",
                "local_function_statement",
            ],
            symbols: &[
                ("method_declaration", "method"),
                ("constructor_declaration", "method"),
                ("local_function_statement", "method"),
                ("class_declaration", "class"),
                ("struct_declaration", "struct"),
                ("interface_declaration", "interface"),
                ("enum_declaration", "enum"),
                ("record_declaration", "record"),
                ("namespace_declaration", "namespace"),
                ("file_scoped_namespace_declaration", "namespace"),
            ],
            symbol_if: Some(csharp_symbol),
            pattern_wrappers: &[
                ("class __LW { object __lf() { return (", "); } }"),
                ("class __LW { void __lf() {\n", "\n} }"),
                ("class __LW {\n", "\n}"),
                ("", ""),
            ],
            scopes: Some(crate::scopes::Family::CSharp),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Kotlin,
            name: "kotlin",
            aliases: &[],
            exts: &["kt", "kts"],
            grammar: || tree_sitter_kotlin_ng::LANGUAGE.into(),
            functions: &["function_declaration"],
            symbols: &[
                ("function_declaration", "function"),
                ("class_declaration", "class"),
                ("object_declaration", "object"),
                ("type_alias", "type"),
            ],
            symbol_if: Some(kotlin_symbol),
            pattern_wrappers: &[
                ("fun __lw(): Any? = (", ")"),
                ("fun __lw() {\n", "\n}"),
                ("", ""),
            ],
            scopes: Some(crate::scopes::Family::Kotlin),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Scala,
            name: "scala",
            aliases: &[],
            exts: &["scala", "sc"],
            grammar: || tree_sitter_scala::LANGUAGE.into(),
            functions: &["function_definition", "function_declaration"],
            symbols: &[
                ("function_definition", "function"),
                ("function_declaration", "function"),
                ("class_definition", "class"),
                ("object_definition", "object"),
                ("trait_definition", "trait"),
                ("enum_definition", "enum"),
                ("type_definition", "type"),
            ],
            symbol_if: None,
            pattern_wrappers: &[
                ("object __LW { def __lf() = (", ") }"),
                ("object __LW {\n", "\n}"),
                ("", ""),
            ],
            scopes: Some(crate::scopes::Family::Scala),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Swift,
            name: "swift",
            aliases: &[],
            exts: &["swift"],
            grammar: || tree_sitter_swift::LANGUAGE.into(),
            functions: &["function_declaration", "init_declaration"],
            symbols: &[
                ("function_declaration", "function"),
                ("init_declaration", "function"),
                ("class_declaration", "type"),
                ("protocol_declaration", "protocol"),
                ("typealias_declaration", "type"),
            ],
            symbol_if: Some(swift_symbol),
            pattern_wrappers: &[
                ("", ""),
                ("func __lw() -> Any { return (", ") }"),
                ("struct __LW {\n", "\n}"),
            ],
            scopes: Some(crate::scopes::Family::Swift),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Ruby,
            name: "ruby",
            aliases: &[],
            exts: &["rb"],
            grammar: || tree_sitter_ruby::LANGUAGE.into(),
            functions: &["method", "singleton_method"],
            symbols: &[
                ("method", "method"),
                ("singleton_method", "method"),
                ("class", "class"),
                ("module", "module"),
            ],
            symbol_if: Some(ruby_symbol),
            pattern_wrappers: NO_WRAP,
            scopes: Some(crate::scopes::Family::Ruby),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Php,
            name: "php",
            aliases: &[],
            exts: &["php"],
            grammar: || tree_sitter_php::LANGUAGE_PHP.into(),
            functions: &["function_definition", "method_declaration"],
            symbols: &[
                ("function_definition", "function"),
                ("method_declaration", "method"),
                ("class_declaration", "class"),
                ("interface_declaration", "interface"),
                ("trait_declaration", "trait"),
                ("enum_declaration", "enum"),
            ],
            symbol_if: Some(php_symbol),
            pattern_wrappers: &[
                ("<?php\n$__lv = (", ");"),
                ("<?php\n", ";"),
                ("<?php\n", ""),
                ("<?php\nclass __LW {\n", "\n}"),
            ],
            scopes: Some(crate::scopes::Family::Php),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Bash,
            name: "bash",
            aliases: &["shell"],
            exts: &["sh", "bash", "zsh"],
            grammar: || tree_sitter_bash::LANGUAGE.into(),
            functions: &["function_definition"],
            symbols: &[("function_definition", "function")],
            symbol_if: None,
            pattern_wrappers: NO_WRAP,
            scopes: Some(crate::scopes::Family::Bash),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Lua,
            name: "lua",
            aliases: &[],
            exts: &["lua"],
            grammar: || tree_sitter_lua::LANGUAGE.into(),
            functions: &["function_declaration", "function_definition"],
            symbols: &[
                ("function_declaration", "function"),
                ("function_definition", "function"),
            ],
            symbol_if: Some(lua_symbol),
            pattern_wrappers: &[("local __lv = (", ")"), ("", "")],
            scopes: Some(crate::scopes::Family::Lua),
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Hcl,
            name: "hcl",
            aliases: &["terraform"],
            exts: &["hcl", "tf", "tfvars"],
            grammar: || tree_sitter_hcl::LANGUAGE.into(),
            functions: &[],
            symbols: &[("block", "block"), ("attribute", "attr")],
            symbol_if: None,
            pattern_wrappers: &[("", ""), ("__lancet_attr = ", "")],
            scopes: None,
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Html,
            name: "html",
            aliases: &[],
            exts: &["html", "htm"],
            grammar: || tree_sitter_html::LANGUAGE.into(),
            functions: &[],
            symbols: &[],
            symbol_if: None,
            pattern_wrappers: NO_WRAP,
            scopes: None,
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Css,
            name: "css",
            aliases: &[],
            exts: &["css"],
            grammar: || tree_sitter_css::LANGUAGE.into(),
            functions: &[],
            symbols: &[("rule_set", "rule")],
            symbol_if: None,
            pattern_wrappers: &[("", ""), (".__lw { ", " }")],
            scopes: None,
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Json,
            name: "json",
            aliases: &[],
            exts: &["json", "jsonc"],
            grammar: || tree_sitter_json::LANGUAGE.into(),
            functions: &[],
            symbols: &[],
            symbol_if: Some(json_symbol),
            pattern_wrappers: &[("", ""), ("{ ", " }")],
            scopes: None,
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Yaml,
            name: "yaml",
            aliases: &[],
            exts: &["yaml", "yml"],
            grammar: || tree_sitter_yaml::LANGUAGE.into(),
            functions: &[],
            symbols: &[("block_mapping_pair", "key")],
            symbol_if: None,
            pattern_wrappers: NO_WRAP,
            scopes: None,
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Toml,
            name: "toml",
            aliases: &[],
            exts: &["toml"],
            grammar: || tree_sitter_toml_ng::LANGUAGE.into(),
            functions: &[],
            symbols: &[("table", "table"), ("table_array_element", "table")],
            symbol_if: Some(toml_symbol),
            pattern_wrappers: NO_WRAP,
            scopes: None,
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Sql,
            name: "sql",
            aliases: &[],
            exts: &["sql"],
            grammar: || tree_sitter_sequel::LANGUAGE.into(),
            functions: &["create_function"],
            symbols: &[
                ("create_table", "table"),
                ("create_view", "view"),
                ("create_function", "function"),
                ("create_index", "index"),
                ("create_trigger", "trigger"),
                ("create_type", "type"),
            ],
            symbol_if: None,
            pattern_wrappers: NO_WRAP,
            scopes: None,
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Proto,
            name: "proto",
            aliases: &["protobuf"],
            exts: &["proto"],
            grammar: || tree_sitter_proto::LANGUAGE.into(),
            functions: &["rpc"],
            symbols: &[
                ("message", "message"),
                ("enum", "enum"),
                ("service", "service"),
                ("rpc", "rpc"),
            ],
            symbol_if: None,
            pattern_wrappers: NO_WRAP,
            scopes: None,
            pattern_wrappers_semi: None,
        },
        LangSpec {
            lang: Lang::Nix,
            name: "nix",
            aliases: &[],
            exts: &["nix"],
            grammar: || tree_sitter_nix::LANGUAGE.into(),
            functions: &["function_expression"],
            symbols: &[("binding", "binding")],
            symbol_if: None,
            pattern_wrappers: NO_WRAP,
            scopes: None,
            pattern_wrappers_semi: None,
        },
    ];

    pub fn supports_path(path: &Path) -> bool {
        Lang::from_path(path).is_some()
    }

    thread_local! {
        static PARSER: RefCell<(Option<Lang>, Parser)> = RefCell::new((None, Parser::new()));
    }

    /// Parses `src` as `lang` with this thread's parser (one per thread, reused).
    pub fn parse_tree(lang: Lang, src: &[u8]) -> Option<Tree> {
        PARSER.with(|cell| {
            let mut st = cell.borrow_mut();
            if st.0 != Some(lang) {
                st.1.set_language(&lang.language()).ok()?;
                st.0 = Some(lang);
            }
            st.1.parse(src, None)
        })
    }

    /// `.h` is shared by C and C++: a header with C++-only lines (`namespace`,
    /// `template`, an access specifier, `class X : public Y`) is parsed as C++.
    /// Only the start of the file is read.
    pub fn is_cpp_header(path: &Path, src: &[u8]) -> bool {
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("h"))
        {
            return false;
        }
        let head = &src[..src.len().min(64 * 1024)];
        String::from_utf8_lossy(head).lines().any(|l| {
            let t = l.trim_start();
            t.starts_with("namespace ")
                || t.starts_with("template<")
                || t.starts_with("template <")
                || matches!(t.trim_end(), "public:" | "private:" | "protected:")
                || (t.starts_with("class ") && t.contains(" : public "))
                || t.starts_with("extern \"C++\"")
        })
    }

    /// Number of Tree-sitter ERROR / MISSING nodes in `tree`.
    pub fn error_count(tree: &Tree) -> usize {
        let root = tree.root_node();
        if !root.has_error() {
            return 0;
        }
        let mut n = 0;
        visit_dfs(root, |node| {
            n += (node.is_error() || node.is_missing()) as usize
        });
        n
    }

    /// A parsed source file. Parse once, then read every structural view from it
    /// (symbols, function spans, identifiers, syntax errors, scopes).
    pub struct Syntax {
        pub lang: Lang,
        pub tree: Tree,
    }

    /// `None` for a file whose language lancet doesn't parse.
    pub fn parse(path: &Path, src: &[u8]) -> Option<Syntax> {
        let mut lang = Lang::from_path(path)?;
        if lang == Lang::C && is_cpp_header(path, src) {
            lang = Lang::Cpp;
        }
        Some(Syntax {
            lang,
            tree: parse_tree(lang, src)?,
        })
    }

    /// Byte ranges of test code inside a source file: Rust `#[test]` functions
    /// and `#[cfg(test)]` modules, Python `test_*` functions and `Test*`
    /// classes, JS/TS `describe` / `it` / `test` blocks. Other languages keep
    /// their tests in separate files (see [`super::is_test_path`]).
    pub fn test_ranges(lang: Lang, root: Node<'_>, src: &[u8]) -> Vec<(usize, usize)> {
        let text = |n: Node<'_>| n.utf8_text(src).unwrap_or("");
        let is_test = |n: Node<'_>| -> Option<usize> {
            match lang {
                Lang::Rust if matches!(n.kind(), "function_item" | "mod_item") => {
                    // Attributes are the item's preceding siblings.
                    let mut start = None;
                    let mut p = n.prev_named_sibling();
                    while let Some(a) = p.filter(|a| a.kind() == "attribute_item") {
                        let t: String = text(a).chars().filter(|c| !c.is_whitespace()).collect();
                        let path = t
                            .trim_start_matches("#[")
                            .split(['(', ']'])
                            .next()
                            .unwrap_or("");
                        if t == "#[cfg(test)]" || path == "test" || path.ends_with("::test") {
                            start = Some(a.start_byte());
                        }
                        p = a.prev_named_sibling();
                    }
                    start
                }
                Lang::Python => {
                    let name = n.child_by_field_name("name").map(text).unwrap_or("");
                    let hit = (n.kind() == "function_definition" && name.starts_with("test"))
                        || (n.kind() == "class_definition" && name.starts_with("Test"));
                    hit.then(|| {
                        n.parent()
                            .filter(|p| p.kind() == "decorated_definition")
                            .unwrap_or(n)
                            .start_byte()
                    })
                }
                Lang::Js | Lang::Ts | Lang::Tsx if n.kind() == "expression_statement" => {
                    // `describe(..)`, `it.only(..)`, `test.each(..)(..)`: the callee's root name.
                    let mut f = n.named_child(0).filter(|c| c.kind() == "call_expression")?;
                    loop {
                        f = match f.kind() {
                            "call_expression" => f.child_by_field_name("function")?,
                            "member_expression" => f.child_by_field_name("object")?,
                            "identifier" => break,
                            _ => return None,
                        };
                    }
                    matches!(text(f), "describe" | "it" | "test" | "suite" | "context")
                        .then(|| n.start_byte())
                }
                _ => None,
            }
        };
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            if let Some(start) = is_test(n) {
                out.push((start, n.end_byte()));
                continue;
            }
            let mut c = n.walk();
            stack.extend(n.named_children(&mut c));
        }
        out
    }

    impl Syntax {
        /// Number of Tree-sitter ERROR / MISSING nodes, or `None` for unsupported files.
        pub fn errors(&self) -> usize {
            error_count(&self.tree)
        }
        /// Whether byte `b` is inside Rust macro arguments (a token tree, with no
        /// scopes to tell a local from an item).
        pub fn in_macro(&self, b: usize) -> bool {
            let mut n = self.tree.root_node().descendant_for_byte_range(b, b);
            while let Some(k) = n {
                if k.kind() == "token_tree" {
                    return true;
                }
                n = k.parent();
            }
            false
        }
        /// See [`test_ranges`].
        pub fn test_ranges(&self, src: &[u8]) -> Vec<(usize, usize)> {
            test_ranges(self.lang, self.tree.root_node(), src)
        }
        pub fn functions(&self, src: &[u8]) -> Vec<CodeSpan> {
            let lang = self.lang;
            let root = self.tree.root_node();
            let mut out = Vec::new();
            visit_dfs(root, |node| {
                let k = node.kind();
                if !is_function_node(lang, k) {
                    return;
                }
                let (name, ns, ne) = if k == "arrow_function" {
                    if let Some(parent) = node.parent() {
                        if parent.kind() == "variable_declarator" {
                            if let Some((nm, s, e)) = resolve_decl_name(lang, parent, src) {
                                (Some(nm), s, e)
                            } else {
                                (None, node.start_byte(), node.start_byte())
                            }
                        } else {
                            (None, node.start_byte(), node.start_byte())
                        }
                    } else {
                        (None, node.start_byte(), node.start_byte())
                    }
                } else if let Some((nm, s, e)) = resolve_decl_name(lang, node, src) {
                    (Some(nm), s, e)
                } else {
                    (None, node.start_byte(), node.start_byte())
                };
                out.push(CodeSpan {
                    name,
                    kind: "function",
                    start: node.start_byte(),
                    end: node.end_byte(),
                    name_start: ns,
                    name_end: ne,
                });
            });
            out.sort_by_key(|s| (s.start, s.end));
            out
        }
        pub fn symbols(&self, src: &[u8]) -> Vec<CodeSpan> {
            let lang = self.lang;
            let root = self.tree.root_node();
            let mut out = Vec::new();
            visit_dfs(root, |node| {
                let Some(kind) = symbol_kind(lang, node) else {
                    return;
                };
                let Some((nm, ns, ne)) = resolve_decl_name(lang, node, src) else {
                    return;
                };
                out.push(CodeSpan {
                    name: Some(nm),
                    kind,
                    start: node.start_byte(),
                    end: node.end_byte(),
                    name_start: ns,
                    name_end: ne,
                });
            });
            out.sort_by_key(|s| (s.name_start, s.name_end));
            out
        }
        /// One parse: the file's declarations, and how many times each code token
        /// (not in a comment or string) whose text passes `keep` occurs.
        pub fn symbols_and_token_counts(
            &self,
            src: &[u8],
            keep: &dyn Fn(&str) -> bool,
        ) -> (Vec<CodeSpan>, std::collections::HashMap<String, usize>) {
            let lang = self.lang;
            let root = self.tree.root_node();
            let mut syms = Vec::new();
            let mut counts = std::collections::HashMap::new();
            // Comments and strings are skipped whole on the way down: asking each
            // leaf for its ancestors costs O(depth²) (tree-sitter nodes have no
            // parent pointer).
            visit_dfs_pruned(root, |node| {
                if is_comment_or_string_kind(node.kind()) {
                    return false;
                }
                if node.child_count() == 0 {
                    if let Ok(t) = std::str::from_utf8(&src[node.byte_range()]) {
                        if keep(t) {
                            match counts.get_mut(t) {
                                Some(n) => *n += 1,
                                None => {
                                    counts.insert(t.to_string(), 1);
                                }
                            }
                        }
                    }
                    return false;
                }
                let Some(kind) = symbol_kind(lang, node) else {
                    return true;
                };
                if let Some((nm, ns, ne)) = resolve_decl_name(lang, node, src) {
                    syms.push(CodeSpan {
                        name: Some(nm),
                        kind,
                        start: node.start_byte(),
                        end: node.end_byte(),
                        name_start: ns,
                        name_end: ne,
                    });
                }
                true
            });
            (syms, counts)
        }
        /// Return `(start_byte, end_byte)` of all non-comment, non-string AST leaf tokens matching `ident`.
        pub fn identifiers(&self, src: &[u8], ident: &str) -> Vec<(usize, usize, IdRole)> {
            let target = ident.as_bytes();
            let lang = self.lang;
            let root = self.tree.root_node();
            let mut out = Vec::new();
            visit_dfs(root, |node| {
                if node.child_count() != 0 {
                    return;
                }
                let s = node.start_byte();
                let e = node.end_byte();
                if e.saturating_sub(s) != target.len() || &src[s..e] != target {
                    return;
                }
                if is_comment_or_string(node) {
                    return;
                }
                let role = match (lang, node.parent()) {
                    (Lang::Rust, _) if node.kind() == "field_identifier" => IdRole::Member,
                    // `x.name` / `name: value` inside a macro's token tree
                    (Lang::Rust, Some(p))
                        if p.kind() == "token_tree"
                            && (node.prev_sibling().is_some_and(|b| b.kind() == ".")
                                || node.next_sibling().is_some_and(|b| b.kind() == ":")) =>
                    {
                        IdRole::Member
                    }
                    (Lang::Rust, Some(p))
                        if p.kind() == "function_item"
                            && p.child_by_field_name("name")
                                .is_some_and(|n| n.id() == node.id()) =>
                    {
                        let mut a = p.parent();
                        while let Some(x) = a {
                            if matches!(x.kind(), "impl_item" | "trait_item") {
                                break;
                            }
                            a = x.parent();
                        }
                        if a.is_none() {
                            IdRole::FreeFn
                        } else {
                            IdRole::Plain
                        }
                    }
                    (Lang::Python, Some(p))
                        if p.kind() == "attribute"
                            && p.child_by_field_name("attribute")
                                .is_some_and(|n| n.id() == node.id()) =>
                    {
                        IdRole::Attr
                    }
                    (Lang::Js | Lang::Ts | Lang::Tsx, _)
                        if node.kind() == "property_identifier" =>
                    {
                        IdRole::Attr
                    }
                    _ => IdRole::Plain,
                };
                out.push((s, e, role));
            });
            out.sort_unstable_by_key(|x| (x.0, x.1));
            out
        }
    }

    fn node_text_clean(node: Node<'_>, src: &[u8]) -> Option<(String, usize, usize)> {
        let s = std::str::from_utf8(&src[node.start_byte()..node.end_byte()]).ok()?;
        let trimmed = s.trim().trim_matches(['"', '\'']);
        (!trimmed.is_empty()).then(|| (trimmed.to_string(), node.start_byte(), node.end_byte()))
    }

    fn visit_dfs(root: Node<'_>, mut f: impl FnMut(Node<'_>)) {
        let mut cursor = root.walk();
        let mut descend = true;
        loop {
            if descend {
                f(cursor.node());
                if cursor.goto_first_child() {
                    continue;
                }
            }
            if cursor.goto_next_sibling() {
                descend = true;
            } else if cursor.goto_parent() {
                descend = false;
            } else {
                break;
            }
        }
    }

    /// Depth-first like [`visit_dfs`], but `f` returning false skips the node's children.
    fn visit_dfs_pruned(root: Node<'_>, mut f: impl FnMut(Node<'_>) -> bool) {
        let mut cursor = root.walk();
        let mut descend = true;
        loop {
            if descend && f(cursor.node()) && cursor.goto_first_child() {
                continue;
            }
            if cursor.goto_next_sibling() {
                descend = true;
            } else if cursor.goto_parent() {
                descend = false;
            } else {
                break;
            }
        }
    }

    /// Recursively unwrap C/C++ declarators (`*foo(...)`, `Class::method(...)`) to the identifier token.
    fn declarator_ident(node: Node<'_>, src: &[u8]) -> Option<(String, usize, usize)> {
        let k = node.kind();
        if matches!(
            k,
            "identifier"
                | "field_identifier"
                | "type_identifier"
                | "destructor_name"
                | "operator_name"
        ) {
            return node_text_clean(node, src);
        }
        if k == "qualified_identifier" || k == "scoped_identifier" {
            if let Some(name_n) = node.child_by_field_name("name") {
                return declarator_ident(name_n, src);
            }
            return node_text_clean(node, src);
        }
        if let Some(inner) = node.child_by_field_name("declarator") {
            return declarator_ident(inner, src);
        }
        let mut cur = node.walk();
        for c in node.named_children(&mut cur) {
            if let Some(found) = declarator_ident(c, src) {
                return Some(found);
            }
        }
        None
    }

    /// Universal declaration name resolver across 27 grammars.
    fn resolve_decl_name(lang: Lang, node: Node<'_>, src: &[u8]) -> Option<(String, usize, usize)> {
        // Declarations whose name sits one level down.
        fn first<'t>(n: Node<'t>, kinds: &[&str]) -> Option<Node<'t>> {
            let mut c = n.walk();
            let found = n.named_children(&mut c).find(|k| kinds.contains(&k.kind()));
            found
        }
        match (lang, node.kind()) {
            (Lang::Kotlin, "property_declaration") => {
                let v = first(node, &["variable_declaration"])?;
                return node_text_clean(first(v, &["identifier", "simple_identifier"])?, src);
            }
            (Lang::Java | Lang::CSharp, "field_declaration") => {
                let mut v = node;
                if let Some(d) = first(node, &["variable_declaration"]) {
                    v = d;
                }
                let d = v
                    .child_by_field_name("declarator")
                    .or_else(|| first(v, &["variable_declarator"]))?;
                let n = d
                    .child_by_field_name("name")
                    .or_else(|| first(d, &["identifier"]))?;
                return node_text_clean(n, src);
            }
            (Lang::Php, "const_element") => return node_text_clean(first(node, &["name"])?, src),
            (Lang::Lua, "assignment_statement" | "variable_declaration") => {
                let a = if node.kind() == "variable_declaration" {
                    first(node, &["assignment_statement"])?
                } else {
                    node
                };
                let l = first(a, &["variable_list"])?;
                let n = l
                    .child_by_field_name("name")
                    .or_else(|| first(l, &["identifier"]))?;
                return node_text_clean(n, src);
            }
            _ => {}
        }
        if let Some(n) = node.child_by_field_name("name") {
            return node_text_clean(n, src);
        }
        if matches!(lang, Lang::C | Lang::Cpp) {
            if let Some(d) = node.child_by_field_name("declarator") {
                return declarator_ident(d, src);
            }
        }
        if let Some(k) = node.child_by_field_name("key") {
            return node_text_clean(k, src);
        }
        if let Some(a) = node.child_by_field_name("attrpath") {
            return node_text_clean(a, src);
        }
        // Fallback: inspect direct named children for identifier-like nodes (used by Kotlin, Zig, Swift, HCL, etc.)
        let mut cur = node.walk();
        let children: Vec<Node<'_>> = node.named_children(&mut cur).collect();
        if lang == Lang::Hcl && node.kind() == "block" {
            // `resource "aws_s3_bucket" "main"` -> join type + labels cleanly
            let parts: Vec<(String, usize, usize)> = children
                .iter()
                .filter(|c| matches!(c.kind(), "identifier" | "string_lit"))
                .filter_map(|c| node_text_clean(*c, src))
                .collect();
            if let Some(first) = parts.first() {
                let joined = parts
                    .iter()
                    .map(|p| p.0.as_str())
                    .collect::<Vec<_>>()
                    .join(".");
                let last_end = parts.last().unwrap().2;
                return Some((joined, first.1, last_end));
            }
        }
        for c in children {
            if matches!(
                c.kind(),
                "identifier"
                    | "simple_identifier"
                    | "type_identifier"
                    | "constant"
                    | "word"
                    | "function_name"
                    | "property_identifier"
                    | "bare_key"
                    | "dotted_key"
                    | "selectors"
                    | "object_reference"
                    | "message_name"
                    | "enum_name"
                    | "service_name"
                    | "rpc_name"
            ) {
                return node_text_clean(c, src);
            }
            if c.kind() == "fn_proto" {
                if let Some(res) = resolve_decl_name(lang, c, src) {
                    return Some(res);
                }
            }
        }
        None
    }

    fn is_function_node(lang: Lang, k: &str) -> bool {
        lang.spec().functions.contains(&k)
    }

    fn symbol_kind(lang: Lang, node: Node<'_>) -> Option<&'static str> {
        let spec = lang.spec();
        let k = node.kind();
        spec.symbols
            .iter()
            .find(|(kind, _)| *kind == k)
            .map(|&(_, sym)| sym)
            .or_else(|| spec.symbol_if.and_then(|f| f(node)))
    }

    /// Number of Tree-sitter ERROR / MISSING nodes, or `None` for unsupported files.
    pub fn syntax_errors(path: &Path, src: &[u8]) -> Option<usize> {
        parse(path, src).map(|s| s.errors())
    }

    pub fn extract_functions(path: &Path, src: &[u8]) -> Option<Vec<CodeSpan>> {
        parse(path, src).map(|s| s.functions(src))
    }

    pub fn extract_symbols(path: &Path, src: &[u8]) -> Option<Vec<CodeSpan>> {
        parse(path, src).map(|s| s.symbols(src))
    }

    /// For each span, the names of what encloses it, innermost first: classes,
    /// modules and other declarations, a Rust `impl` block's type, a Go method's
    /// receiver type. `Config.__init__` and `Foo::new` are matched against these.
    pub fn symbol_containers(path: &Path, src: &[u8], spans: &[CodeSpan]) -> Vec<Vec<String>> {
        let Some(syn) = parse(path, src) else {
            return vec![Vec::new(); spans.len()];
        };
        let root = syn.tree.root_node();
        let type_name = |t: &str| -> String {
            let t = t.split(['<', '[']).next().unwrap_or(t);
            let t = t.rsplit("::").next().unwrap_or(t);
            t.trim_matches(|c: char| !(c.is_alphanumeric() || c == '_'))
                .to_string()
        };
        spans
            .iter()
            .map(|sp| {
                let mut names = Vec::new();
                let mut cur = root.descendant_for_byte_range(sp.name_start, sp.name_end);
                while let Some(x) = cur {
                    let own = x.start_byte() == sp.start && x.end_byte() == sp.end;
                    match x.kind() {
                        "impl_item" => {
                            if let Some(t) = x.child_by_field_name("type") {
                                names.push(type_name(&String::from_utf8_lossy(
                                    &src[t.byte_range()],
                                )));
                            }
                        }
                        "method_declaration" if syn.lang == Lang::Go => {
                            if let Some(r) = x.child_by_field_name("receiver") {
                                let r = String::from_utf8_lossy(&src[r.byte_range()]);
                                let last = r
                                    .trim_matches(['(', ')'])
                                    .split_whitespace()
                                    .last()
                                    .unwrap_or("");
                                names.push(type_name(last));
                            }
                        }
                        _ if !own
                            && x.end_byte() - x.start_byte() > sp.end - sp.start
                            && symbol_kind(syn.lang, x).is_some() =>
                        {
                            if let Some((nm, ..)) = resolve_decl_name(syn.lang, x, src) {
                                names.push(nm);
                            }
                        }
                        _ => {}
                    }
                    cur = x.parent();
                }
                names.retain(|n| !n.is_empty());
                names
            })
            .collect()
    }

    fn is_comment_or_string_kind(k: &str) -> bool {
        k.ends_with("comment")
            || k.contains("string")
            || k.contains("char_literal")
            || k == "rune_literal"
    }

    fn is_comment_or_string(node: Node<'_>) -> bool {
        let mut cur = Some(node);
        while let Some(n) = cur {
            if is_comment_or_string_kind(n.kind()) {
                return true;
            }
            cur = n.parent();
        }
        false
    }

    /// One parse: the file's declarations, and how many times each code token
    /// (not in a comment or string) whose text passes `keep` occurs.
    pub fn symbols_and_token_counts(
        path: &Path,
        src: &[u8],
        keep: &dyn Fn(&str) -> bool,
    ) -> Option<(Vec<CodeSpan>, std::collections::HashMap<String, usize>)> {
        parse(path, src).map(|s| s.symbols_and_token_counts(src, keep))
    }
}

#[cfg(all(test, feature = "ast"))]
mod tests {
    use super::imp::Lang;
    use std::path::Path;

    #[test]
    fn cpp_headers_are_told_from_c_headers() {
        use super::imp::is_cpp_header;
        let h = Path::new("x.h");
        assert!(is_cpp_header(
            h,
            b"#pragma once\nnamespace llvm {\nclass A;\n}\n"
        ));
        assert!(is_cpp_header(
            h,
            b"class B : public A {\npublic:\n  int x;\n};\n"
        ));
        assert!(is_cpp_header(h, b"template <typename T> struct V;\n"));
        // C headers, including ones that use C++ keywords as names.
        assert!(!is_cpp_header(
            h,
            b"struct list_head *new;\nstatic inline void f(void) {}\n"
        ));
        assert!(!is_cpp_header(
            h,
            b"#ifdef __cplusplus\nextern \"C\" {\n#endif\n"
        ));
        assert!(!is_cpp_header(Path::new("x.c"), b"namespace x {}"));
    }

    #[test]
    fn lang_table_matches_the_enum_and_old_names() {
        for (i, l) in Lang::ALL.iter().enumerate() {
            assert_eq!(l.spec().lang, *l, "LANGS[{i}] is out of order");
            assert_eq!(Lang::parse(l.name()), Some(*l));
            assert!(l.language().node_kind_count() > 0);
        }
        // `--lang` words and extensions that worked before the table.
        for (w, l) in [
            ("rs", Lang::Rust),
            ("pyi", Lang::Python),
            ("jsx", Lang::Js),
            ("mts", Lang::Ts),
            ("golang", Lang::Go),
            ("c++", Lang::Cpp),
            ("hpp", Lang::Cpp),
            ("c#", Lang::CSharp),
            ("kts", Lang::Kotlin),
            ("sc", Lang::Scala),
            ("shell", Lang::Bash),
            ("zsh", Lang::Bash),
            ("terraform", Lang::Hcl),
            ("tfvars", Lang::Hcl),
            ("htm", Lang::Html),
            ("jsonc", Lang::Json),
            ("yml", Lang::Yaml),
            ("TOML", Lang::Toml),
            ("sql", Lang::Sql),
            ("protobuf", Lang::Proto),
            ("nix", Lang::Nix),
        ] {
            assert_eq!(Lang::parse(w), Some(l), "{w}");
        }
        assert_eq!(Lang::parse("cobol"), None);
        // `.h` is C (C++ lists it too, for `--lang cpp` directory searches).
        assert_eq!(Lang::from_path(Path::new("x.h")), Some(Lang::C));
        assert!(Lang::Cpp.extensions().contains(&"h"));
    }

    #[test]
    fn sql_proto_nix_symbol_extraction() {
        let sql =
            b"CREATE TABLE users (id INT);\nCREATE VIEW active_users AS SELECT * FROM users;\n";
        let syms = super::parse(Path::new("schema.sql"), sql)
            .unwrap()
            .symbols(sql);
        let names: Vec<(&str, &str)> = syms
            .iter()
            .map(|s| (s.kind, s.name.as_deref().unwrap_or("")))
            .collect();
        assert!(names.contains(&("table", "users")), "sql: {names:?}");
        assert!(names.contains(&("view", "active_users")), "sql: {names:?}");

        let proto = b"syntax = \"proto3\";\nmessage User { string id = 1; }\nenum Role { ADMIN = 0; }\nservice Auth { rpc Login(User) returns (User); }\n";
        let syms = super::parse(Path::new("auth.proto"), proto)
            .unwrap()
            .symbols(proto);
        let names: Vec<(&str, &str)> = syms
            .iter()
            .map(|s| (s.kind, s.name.as_deref().unwrap_or("")))
            .collect();
        assert!(names.contains(&("message", "User")), "proto: {names:?}");
        assert!(names.contains(&("enum", "Role")), "proto: {names:?}");
        assert!(names.contains(&("service", "Auth")), "proto: {names:?}");
        assert!(names.contains(&("rpc", "Login")), "proto: {names:?}");

        let nix = b"{ pkgs }: { packages.default = pkgs.hello; buildInputs = []; }\n";
        let syms = super::parse(Path::new("flake.nix"), nix)
            .unwrap()
            .symbols(nix);
        let names: Vec<(&str, &str)> = syms
            .iter()
            .map(|s| (s.kind, s.name.as_deref().unwrap_or("")))
            .collect();
        assert!(
            names.contains(&("binding", "packages.default")),
            "nix: {names:?}"
        );
        assert!(
            names.contains(&("binding", "buildInputs")),
            "nix: {names:?}"
        );
    }
}

#[cfg(not(feature = "ast"))]
mod imp {
    use super::CodeSpan;
    use std::path::Path;

    pub const ENABLED: bool = false;
    pub fn supports_path(_path: &Path) -> bool {
        false
    }
    pub fn syntax_errors(_path: &Path, _src: &[u8]) -> Option<usize> {
        None
    }
    pub fn extract_functions(_path: &Path, _src: &[u8]) -> Option<Vec<CodeSpan>> {
        None
    }
    pub fn extract_symbols(_path: &Path, _src: &[u8]) -> Option<Vec<CodeSpan>> {
        None
    }
    pub fn symbol_containers(_path: &Path, _src: &[u8], spans: &[CodeSpan]) -> Vec<Vec<String>> {
        vec![Vec::new(); spans.len()]
    }
    /// Without the `ast` feature nothing is parsed, so no `Syntax` value exists.
    pub enum Syntax {}
    pub fn parse(_path: &Path, _src: &[u8]) -> Option<Syntax> {
        None
    }
    impl Syntax {
        pub fn functions(&self, _src: &[u8]) -> Vec<CodeSpan> {
            match *self {}
        }
        pub fn symbols(&self, _src: &[u8]) -> Vec<CodeSpan> {
            match *self {}
        }
        pub fn identifiers(&self, _src: &[u8], _ident: &str) -> Vec<(usize, usize, super::IdRole)> {
            match *self {}
        }
        pub fn test_ranges(&self, _src: &[u8]) -> Vec<(usize, usize)> {
            match *self {}
        }
        pub fn in_macro(&self, _b: usize) -> bool {
            match *self {}
        }
    }
    #[allow(clippy::type_complexity)]
    pub fn symbols_and_token_counts(
        _path: &Path,
        _src: &[u8],
        _keep: &dyn Fn(&str) -> bool,
    ) -> Option<(Vec<CodeSpan>, std::collections::HashMap<String, usize>)> {
        None
    }
}

#[cfg(feature = "ast")]
pub use imp::test_ranges;
#[cfg(feature = "ast")]
pub use imp::{error_count, parse_tree, Lang};
pub use imp::{
    extract_functions, extract_symbols, parse, supports_path, symbol_containers,
    symbols_and_token_counts, syntax_errors, Syntax, ENABLED,
};

/// A file that holds only tests, by the usual naming conventions: a `test`,
/// `tests`, `__tests__` or `spec` directory, Maven's `src/test`, or a name like
/// `x_test.go`, `test_x.py`, `x.test.ts`, `x_spec.rb`, `XTest.java`.
/// [`is_test_path`] for a path as output shows it, judged only below the search
/// root it came from, so a checkout that itself sits in a `test/` folder still counts.
pub fn is_test_file(shown: &str, roots: &[std::path::PathBuf]) -> bool {
    let inner = roots
        .iter()
        .filter_map(|r| shown.strip_prefix(r.to_str()?))
        .max_by_key(|s| shown.len() - s.len())
        .unwrap_or(shown);
    is_test_path(inner)
}

pub fn is_test_path(p: &str) -> bool {
    let p = p.replace('\\', "/");
    let mut parts: Vec<&str> = p
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .collect();
    let Some(file) = parts.pop() else {
        return false;
    };
    if parts.iter().any(|d| {
        matches!(
            d.to_ascii_lowercase().as_str(),
            "test" | "tests" | "__tests__" | "spec"
        )
    }) {
        return true;
    }
    let (stem, ext) = file.rsplit_once('.').unwrap_or((file, ""));
    let lower = stem.to_ascii_lowercase();
    lower.ends_with("_test")
        || lower.ends_with("_spec")
        || lower.ends_with(".test")
        || lower.ends_with(".spec")
        || (ext == "py" && (lower.starts_with("test_") || lower == "conftest"))
        || (matches!(ext, "java" | "kt" | "scala" | "cs" | "swift")
            && (stem.ends_with("Test") || stem.ends_with("Tests") || stem.ends_with("Spec")))
}
