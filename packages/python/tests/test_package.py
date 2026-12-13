from quanttide_consult import DOMAIN, __version__


def test_version():
    assert __version__ == "0.0.0"


def test_domain():
    assert DOMAIN == "consulting-management"
