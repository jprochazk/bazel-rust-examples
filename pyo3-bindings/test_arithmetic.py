import pytest
import arithmetic

def test_addition():
    assert arithmetic.evaluate("1+1") == 2.0

def test_multiplication_and_addition():
    assert arithmetic.evaluate("2*3+4") == 10.0

def test_division_with_parentheses():
    assert arithmetic.evaluate("(10-5)/2.5") == 2.0

def test_precedence():
    assert arithmetic.evaluate("2+3*4") == 14.0

def test_parentheses_override_precedence():
    assert arithmetic.evaluate("(2+3)*4") == 20.0

def test_subtraction():
    assert arithmetic.evaluate("5-3") == 2.0

def test_division():
    assert arithmetic.evaluate("10/2") == 5.0

def test_invalid_expression():
    with pytest.raises(ValueError):
        arithmetic.evaluate("1&2")
