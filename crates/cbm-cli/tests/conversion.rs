const CBM: &str = include_str!("../../../examples/ledger.cbm");
const COBOL: &str = include_str!("../../../examples/ledger.cob");
const HELLO: &str = include_str!("../../../examples/hello.cbm");
const HELLO_COB: &str = include_str!("../../../examples/hello.cob");

#[test]
fn equivalent_models() {
    for (cbm, cob) in [(CBM, COBOL), (HELLO, HELLO_COB)] {
        assert_eq!(cbm_cbm::parse(cbm).unwrap(), cbm_cobol::parse(cob).unwrap());
    }
}
#[test]
fn round_trip_both_directions() {
    let a = cbm_cobol::parse(COBOL).unwrap();
    let b = cbm_cbm::parse(&cbm_cbm::emit(&a).unwrap()).unwrap();
    let c = cbm_cobol::parse(&cbm_cobol::emit(&b).unwrap()).unwrap();
    assert_eq!(a, c);
    let a = cbm_cbm::parse(CBM).unwrap();
    let b = cbm_cobol::parse(&cbm_cobol::emit(&a).unwrap()).unwrap();
    let c = cbm_cbm::parse(&cbm_cbm::emit(&b).unwrap()).unwrap();
    assert_eq!(a, c);
}
#[test]
fn unsupported_code_is_rejected() {
    assert!(cbm_cobol::parse(&COBOL.replace("ADD 250 TO BALANCE.", "PERFORM CALC.")).is_err());
    assert!(cbm_cobol::parse(&COBOL.replace("PIC 9(6)", "PIC S9(6) COMP-3")).is_err());
    assert!(cbm_cobol::parse(&format!("{COBOL}\nDISPLAY \"lost\".")).is_err());
    assert!(cbm_cbm::parse(&CBM.replace("balance += 250;", "balance *= 250;")).is_err());
}
#[test]
fn validation_rejects_unknown_duplicate_and_oversized_fields() {
    assert!(cbm_cbm::parse(&CBM.replace("print(balance);", "print(missing);")).is_err());
    assert!(cbm_cbm::parse(&CBM.replace("main {", "uint(6) BALANCE = 1;\nmain {")).is_err());
    assert!(cbm_cbm::parse(&CBM.replace("uint(6)", "uint(2)")).is_err());
}
#[test]
fn preserves_case_and_spaces_inside_literals() {
    let p = cbm_cbm::parse(&HELLO.replace("Hello from CBM", "  Hi There  ")).unwrap();
    assert!(cbm_cobol::emit(&p).unwrap().contains("\"  Hi There  \""));
}
#[test]
fn cli_rejects_overwriting_files() {
    let dir = std::env::temp_dir().join(format!("cbm-cli-test-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let input = dir.join("hello.cbm");
    let output = dir.join("hello.cob");
    std::fs::write(&input, HELLO).unwrap();
    std::fs::write(&output, "original").unwrap();
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_cbm"))
        .arg("transpile")
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(std::fs::read_to_string(&output).unwrap(), "original");
    std::fs::remove_dir_all(dir).unwrap();
}
