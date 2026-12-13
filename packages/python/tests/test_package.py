from quanttide_consult import DOMAIN, __version__


def test_version():
    assert __version__ == "0.1.0-alpha.2"


def test_domain():
    assert DOMAIN == "consulting-management"
