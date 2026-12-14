from pathlib import Path

from quanttide_consult import DOMAIN

SCRIPT = Path(__file__).resolve().parents[3] / "scripts" / "contract.sh"


def _contract_domain() -> str:
    for line in SCRIPT.read_text(encoding="utf-8").splitlines():
        if line.startswith("contract_domain="):
            return line.split("=", 1)[1].strip().strip('"')
    raise AssertionError("contract.sh 应声明 contract_domain")


def test_contract_matches_script():
    assert DOMAIN == _contract_domain()
