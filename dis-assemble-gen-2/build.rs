const SISO_REF_DIR: &str = "./definitions/enumerations/";
const SISO_REF_FILE: &str = "SISO-REF-010.xml";
const OVERRIDES_FILE: &str = "overrides.toml";

fn main() {
    let _uid_index = dis_gen_siso_ref_010::execute(SISO_REF_DIR);

    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={SISO_REF_DIR}{OVERRIDES_FILE}");
    println!("cargo::rerun-if-changed={SISO_REF_DIR}{SISO_REF_FILE}");
}
