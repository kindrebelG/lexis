//! The built-in language catalog: comment markers, quotes and reserved words
//! per language, and which file extensions speak it.

use crate::core::reading::language::Lang;
use crate::ports::LanguageCatalog;

pub struct BuiltinLanguages;

impl LanguageCatalog for BuiltinLanguages {
    fn language_of(&self, path: &str) -> Option<&'static Lang> {
        detect(path)
    }
}

const C_BLOCK: &[(&str, &str)] = &[("/*", "*/")];
const NO_BLOCK: &[(&str, &str)] = &[];

macro_rules! lang {
    ($name:expr, $line:expr, $block:expr, $quotes:expr, $triple:expr, $kw:expr) => {
        Lang {
            name: $name,
            line_comments: $line,
            block_comments: $block,
            quotes: $quotes,
            triple_quotes: $triple,
            keywords: $kw,
        }
    };
}

pub static RUST: Lang = lang!("rust", &["//"], C_BLOCK, b"\"", false, &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while", "Some", "None", "Ok", "Err", "Option", "Result",
    "Vec", "String", "Box", "Rc", "Arc", "str", "bool", "char", "u8", "u16", "u32", "u64", "u128",
    "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64", "derive", "cfg", "test",
    "println", "eprintln", "format", "vec", "assert", "assert_eq", "assert_ne", "panic",
    "unwrap", "expect", "into", "from", "clone", "iter", "collect", "map", "Default", "Debug",
    "Clone", "Copy", "PartialEq", "Eq", "Hash", "PartialOrd", "Ord", "Send", "Sync", "Sized",
]);

pub static TS: Lang = lang!("typescript", &["//"], C_BLOCK, b"\"'`", false, &[
    "abstract", "any", "as", "async", "await", "boolean", "break", "case", "catch", "class",
    "const", "constructor", "continue", "debugger", "declare", "default", "delete", "do", "else",
    "enum", "export", "extends", "false", "finally", "for", "from", "function", "get", "if",
    "implements", "import", "in", "infer", "instanceof", "interface", "is", "keyof", "let",
    "module", "namespace", "never", "new", "null", "number", "object", "of", "private",
    "protected", "public", "readonly", "require", "return", "satisfies", "set", "static",
    "string", "super", "switch", "symbol", "this", "throw", "true", "try", "type", "typeof",
    "undefined", "unique", "unknown", "var", "void", "while", "with", "yield", "console",
    "Promise", "Array", "Object", "String", "Number", "Boolean", "Map", "Set", "Date", "Error",
    "JSON", "Math", "Record", "Partial", "Readonly", "Pick", "Omit", "length", "push", "then",
]);

pub static PYTHON: Lang = lang!("python", &["#"], NO_BLOCK, b"\"'", true, &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class",
    "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if",
    "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try",
    "while", "with", "yield", "self", "cls", "print", "len", "range", "str", "int", "float",
    "bool", "list", "dict", "set", "tuple", "isinstance", "super", "__init__", "__name__",
    "__main__", "kwargs", "args", "enumerate", "zip", "open", "Optional", "List", "Dict", "Any",
]);

pub static GO: Lang = lang!("go", &["//"], C_BLOCK, b"\"'`", false, &[
    "break", "case", "chan", "const", "continue", "default", "defer", "else", "fallthrough",
    "for", "func", "go", "goto", "if", "import", "interface", "map", "package", "range",
    "return", "select", "struct", "switch", "type", "var", "nil", "true", "false", "err",
    "error", "string", "int", "int64", "int32", "uint", "uint64", "byte", "rune", "bool",
    "float64", "float32", "make", "len", "cap", "append", "new", "panic", "recover", "fmt",
]);

pub static VERILOG: Lang = lang!("verilog", &["//"], C_BLOCK, b"\"", false, &[
    "module", "endmodule", "input", "output", "inout", "wire", "reg", "logic", "bit", "byte", "int", "integer",
    "assign", "always", "always_ff", "always_comb", "always_latch", "initial", "posedge", "negedge", "begin",
    "end", "if", "else", "case", "casez", "casex", "endcase", "default", "for", "while", "repeat", "forever",
    "function", "endfunction", "task", "endtask", "parameter", "localparam", "genvar", "generate",
    "endgenerate", "typedef", "enum", "struct", "packed", "union", "signed", "unsigned", "package",
    "endpackage", "import", "export", "interface", "endinterface", "modport", "class", "endclass", "extends",
    "virtual", "return", "void", "include", "define", "ifdef", "ifndef", "endif", "timescale", "assert",
    "property", "sequence", "unique", "priority", "automatic", "static", "const", "string", "or", "and", "not",
]);

pub static JAVA: Lang = lang!("java", &["//"], C_BLOCK, b"\"'", false, &[
    "abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class", "const",
    "continue", "default", "do", "double", "else", "enum", "extends", "final", "finally",
    "float", "for", "goto", "if", "implements", "import", "instanceof", "int", "interface",
    "long", "native", "new", "package", "private", "protected", "public", "return", "short",
    "static", "strictfp", "super", "switch", "synchronized", "this", "throw", "throws",
    "transient", "try", "void", "volatile", "while", "true", "false", "null", "var", "val",
    "fun", "object", "when", "override", "String", "Integer", "Long", "List", "Map", "Override",
    "data", "sealed", "open", "internal", "lateinit", "companion", "suspend", "is", "in",
]);

pub static C: Lang = lang!("c", &["//"], C_BLOCK, b"\"'", false, &[
    "auto", "break", "case", "char", "const", "continue", "default", "do", "double", "else",
    "enum", "extern", "float", "for", "goto", "if", "inline", "int", "long", "register",
    "restrict", "return", "short", "signed", "sizeof", "static", "struct", "switch", "typedef",
    "union", "unsigned", "void", "volatile", "while", "class", "namespace", "template",
    "typename", "public", "private", "protected", "virtual", "override", "using", "new",
    "delete", "this", "nullptr", "true", "false", "NULL", "bool", "auto", "std", "include",
    "define", "ifdef", "ifndef", "endif", "pragma", "size_t", "uint8_t", "uint32_t",
    "uint64_t", "int32_t", "int64_t", "constexpr", "noexcept", "operator", "friend",
]);

pub static SWIFT: Lang = lang!("swift", &["//"], C_BLOCK, b"\"", true, &[
    "associatedtype", "class", "deinit", "enum", "extension", "fileprivate", "func", "import",
    "init", "inout", "internal", "let", "open", "operator", "private", "protocol", "public",
    "static", "struct", "subscript", "typealias", "var", "break", "case", "continue",
    "default", "defer", "do", "else", "fallthrough", "for", "guard", "if", "in", "repeat",
    "return", "switch", "where", "while", "as", "catch", "false", "is", "nil", "rethrows",
    "super", "self", "Self", "throw", "throws", "true", "try", "async", "await", "some", "any",
    "String", "Int", "Double", "Float", "Bool", "Array", "Dictionary", "Optional", "weak",
    "override", "final", "lazy", "mutating", "convenience", "required", "actor",
]);

pub static RUBY: Lang = lang!("ruby", &["#"], NO_BLOCK, b"\"'", false, &[
    "alias", "and", "begin", "break", "case", "class", "def", "defined", "do", "else", "elsif",
    "end", "ensure", "false", "for", "if", "in", "module", "next", "nil", "not", "or", "redo",
    "rescue", "retry", "return", "self", "super", "then", "true", "undef", "unless", "until",
    "when", "while", "yield", "require", "attr_accessor", "attr_reader", "puts", "private",
]);

pub static PHP: Lang = lang!("php", &["//", "#"], C_BLOCK, b"\"'", false, &[
    "abstract", "and", "array", "as", "break", "callable", "case", "catch", "class", "clone",
    "const", "continue", "declare", "default", "do", "echo", "else", "elseif", "empty",
    "extends", "final", "finally", "fn", "for", "foreach", "function", "global", "if",
    "implements", "include", "instanceof", "interface", "isset", "list", "match", "namespace",
    "new", "or", "print", "private", "protected", "public", "require", "return", "static",
    "switch", "this", "throw", "trait", "try", "unset", "use", "var", "while", "null", "true",
    "false",
]);

pub static CSHARP: Lang = lang!("csharp", &["//"], C_BLOCK, b"\"'", false, &[
    "abstract", "as", "base", "bool", "break", "case", "catch", "class", "const", "continue",
    "decimal", "default", "delegate", "do", "double", "else", "enum", "event", "explicit",
    "extern", "false", "finally", "float", "for", "foreach", "get", "if", "implicit", "in",
    "int", "interface", "internal", "is", "lock", "long", "namespace", "new", "null", "object",
    "out", "override", "params", "private", "protected", "public", "readonly", "ref", "return",
    "sealed", "set", "static", "string", "struct", "switch", "this", "throw", "true", "try",
    "typeof", "using", "var", "virtual", "void", "while", "async", "await", "Task", "List",
]);

pub static SHELL: Lang = lang!("shell", &["#"], NO_BLOCK, b"\"'", false, &[
    "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "case", "esac",
    "function", "return", "local", "export", "echo", "exit", "set", "unset", "readonly",
    "shift", "source", "true", "false",
]);

pub static SQL: Lang = lang!("sql", &["--"], C_BLOCK, b"\"'", false, &[
    "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE", "CREATE",
    "TABLE", "INDEX", "ALTER", "DROP", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "ON", "AND",
    "OR", "NOT", "NULL", "PRIMARY", "KEY", "FOREIGN", "REFERENCES", "AS", "GROUP", "BY",
    "ORDER", "LIMIT", "select", "from", "where", "insert", "into", "values", "update", "set",
    "delete", "create", "table", "index", "alter", "drop", "join", "left", "on", "and", "or",
    "not", "null", "primary", "key", "references", "as", "group", "by", "order", "limit",
]);

pub static LUA: Lang = lang!("lua", &["--"], NO_BLOCK, b"\"'", false, &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if",
    "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
]);

pub static ELIXIR: Lang = lang!("elixir", &["#"], NO_BLOCK, b"\"'", true, &[
    "def", "defp", "defmodule", "do", "end", "fn", "if", "else", "case", "cond", "when",
    "with", "alias", "import", "require", "use", "true", "false", "nil", "and", "or", "not",
]);

pub static JULIA: Lang = lang!("julia", &["#"], &[("#=", "=#")], b"\"", true, &[
    "function", "end", "if", "else", "elseif", "for", "while", "return", "module", "using",
    "import", "export", "struct", "mutable", "abstract", "type", "const", "let", "begin",
    "do", "in", "true", "false", "nothing", "macro", "quote", "try", "catch", "finally",
]);

pub static GENERIC_HASH: Lang = lang!("config", &["#"], NO_BLOCK, b"\"'", false, &[
    "true", "false", "null", "yes", "no", "on", "off",
]);

pub static MARKUP: Lang = lang!("markup", &["//"], &[("<!--", "-->"), ("/*", "*/")], b"\"'`", false, &[
    "div", "span", "class", "className", "style", "script", "template", "href", "src", "const",
    "let", "function", "return", "import", "export", "default", "if", "else", "true", "false",
    "null", "this", "html", "head", "body", "meta", "link", "title",
]);

pub static WGSL: Lang = lang!("shader", &["//"], C_BLOCK, b"\"", false, &[
    "fn", "let", "var", "const", "struct", "return", "if", "else", "for", "loop", "break",
    "continue", "uniform", "in", "out", "inout", "void", "float", "int", "vec2", "vec3",
    "vec4", "mat4", "f32", "u32", "i32", "array", "storage", "read", "write", "workgroup",
]);

/// Detect a language from a file name or path. `None` for files lexis skips.
pub fn detect(path: &str) -> Option<&'static Lang> {
    let name = path.rsplit('/').next()?;
    let (stem, ext) = name.rsplit_once('.')?;
    if stem.is_empty() {
        return None;
    }
    let ext = ext.to_ascii_lowercase();
    Some(match ext.as_str() {
        "rs" => &RUST,
        "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "mts" | "cts" => &TS,
        "py" | "pyi" => &PYTHON,
        "go" => &GO,
        "v" | "sv" | "vh" | "svh" if cfg!(feature = "circuits") => &VERILOG,
        "java" | "kt" | "kts" | "scala" | "groovy" | "dart" => &JAVA,
        "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" | "m" | "mm" | "zig" => &C,
        "swift" => &SWIFT,
        "rb" | "rake" => &RUBY,
        "php" => &PHP,
        "cs" | "fs" => &CSHARP,
        "sh" | "bash" | "zsh" | "fish" => &SHELL,
        "sql" => &SQL,
        "lua" => &LUA,
        "ex" | "exs" => &ELIXIR,
        "jl" => &JULIA,
        "vue" | "svelte" | "astro" | "html" | "htm" => &MARKUP,
        "wgsl" | "glsl" | "hlsl" | "metal" | "frag" | "vert" => &WGSL,
        "toml" | "yaml" | "yml" | "r" | "pl" | "tf" | "hcl" | "nix" => &GENERIC_HASH,
        _ => return None,
    })
}
