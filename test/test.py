import pytest
import numpy as np
import pylib as pl

# Sample data for testing
arr_2d = [[1, 2, 3], [4, 5, 6], [7, 8, 9]]
arr_2d_b = [[9, 8, 7], [6, 5, 4], [3, 2, 1]]
arr_1d = [1, 2, 3]
arr_1d_b = [4, 5, 6]

# Helper to create Np instances

def make_np(data):
    return pl.Np(data)

# ================== Tests ==================

# Test string and repr representations

def test_str_and_repr():
    np_obj = np.array(arr_2d)
    py_obj = make_np(arr_2d)
    assert str(py_obj) == str(np_obj)
    assert repr(py_obj) == str(py_obj)

# Element-wise addition

def test_addition():
    a = make_np(arr_2d)
    b = make_np([[1, 0, 0], [0, 1, 0], [0, 0, 1]])
    c = np.array(arr_2d) + np.array([[1, 0, 0], [0, 1, 0], [0, 0, 1]])
    result = a + b
    assert str(result) == str(c)

# Element-wise addition with mismatched shapes should raise

def test_addition_shape_mismatch():
    a = make_np(arr_2d)
    b = make_np([1, 2, 3])  # 1D
    with pytest.raises(TypeError) as excinfo:
        _ = a + b
    assert "mismatched shape" in str(excinfo.value)

# Element-wise multiplication

def test_multiplication():
    a = make_np(arr_2d)
    b = make_np(arr_2d_b)
    c = np.array(arr_2d) * np.array(arr_2d_b)
    result = a * b
    assert str(result) == str(c)

# Matrix multiplication: 1D dot product

def test_matmul_1d():
    a = make_np(arr_1d)
    b = make_np(arr_1d_b)
    expected = np.dot(np.array(arr_1d), np.array(arr_1d_b))
    result = a @ b  # uses __matmul__
    assert result == expected

# Matrix multiplication: 2D matrix product

def test_matmul_2d():
    A = make_np([[1, 2, 3], [4, 5, 6]])
    B = make_np([[7, 8], [9, 10], [11, 12]])
    expected = np.dot(np.array([[1, 2, 3], [4, 5, 6]]), np.array([[7, 8], [9, 10], [11, 12]]))
    result = A @ B
    assert str(result) == str(expected)
    assert result.nd == 2
    assert result.shape == [2, 2]

# Matrix multiplication with incompatible dimensions should raise

def test_matmul_incompatible():
    A = make_np([[1, 2], [3, 4]])
    B = make_np([[5, 6, 7], [8, 9, 10]])  # 2x3, compatible actually
    # Let's make incompatible: 2x2 times 3x2
    C = make_np([[1, 2], [3, 4], [5, 6]])
    with pytest.raises(RuntimeError) as excinfo:
        _ = A @ C
    assert "inner dimensions" in str(excinfo.value)

# Reshape success

def test_reshape_success():
    a = make_np(arr_2d)
    a.reshape([9])
    assert a.shape == [9]

# Reshape failure due to size mismatch

def test_reshape_failure():
    a = make_np(arr_2d)
    with pytest.raises(TypeError):
        a.reshape([8])

# End of tests
