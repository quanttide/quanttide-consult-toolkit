use std::fs;

use quanttide_consult::DOMAIN;

#[test]
fn contract_matches_script() {
    // cargo test 的工作目录是包根（packages/rust），契约在工具箱根下
    let script = fs::read_to_string("../../scripts/contract.sh")
        .expect("契约脚本 scripts/contract.sh 应存在");
    let expected = script
        .lines()
        .find_map(|line| line.strip_prefix("contract_domain="))
        .map(|value| value.trim().trim_matches('"'))
        .expect("contract.sh 应声明 contract_domain");

    assert_eq!(DOMAIN, expected);
}
