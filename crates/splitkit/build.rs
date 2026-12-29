//! Links the system ICU and names its functions. ICU appends its major
//! version to every exported symbol (`utrans_openU_78`), so the names are
//! generated here from what pkg-config reports: any ICU a distribution
//! ships works without configuration.

use std::path::PathBuf;

const FUNCTIONS: &[(&str, &str)] = &[
    (
        "utrans_openU",
        "(id: *const u16, id_length: i32, dir: i32, rules: *const u16, rules_length: i32, \
         parse_error: *mut ParseError, status: *mut i32) -> *mut Transliterator",
    ),
    (
        "utrans_transUChars",
        "(trans: *const Transliterator, text: *mut u16, text_length: *mut i32, text_capacity: i32, \
         start: i32, limit: *mut i32, status: *mut i32)",
    ),
    ("utrans_close", "(trans: *mut Transliterator)"),
];

fn main() {
    let library = pkg_config::Config::new()
        .probe("icu-i18n")
        .expect("ICU not found: install its development files (icu, libicu-dev or libicu-devel) and pkg-config");
    let major = library.version.split('.').next().unwrap_or_default().to_string();
    let mut code = String::from("unsafe extern \"C\" {\n");
    for (name, signature) in FUNCTIONS {
        code += &format!("    #[link_name = \"{name}_{major}\"]\n    pub fn {name}{signature};\n");
    }
    code += "}\n";
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("icu_functions.rs");
    std::fs::write(out, code).unwrap();
    println!("cargo:rerun-if-changed=build.rs");
}
