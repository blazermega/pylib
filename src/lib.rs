use pyo3::prelude::*;
#[pymodule]
pub mod pylib {
    use pyo3::prelude::*;
    use pyo3::exceptions::PyTypeError;
    use pyo3::{pyclass, IntoPyObjectExt};

    use pyo3::types::PyList;

    #[pyclass]
    #[derive(Clone, Eq, PartialEq)]
    pub struct Np {
        arr: Vec<i32>,//actual data
        #[pyo3(get)]
        nd: usize,//no if dimension ie  it is 1d,2d,3d etc
        #[pyo3(get)]
        shape: Vec<usize>//the shape of the matrix ie 2x2 2x1 etc
    }
    #[pymethods]
    impl Np {
        #[new]
        /// creating a new obj
        pub fn new(array: &Bound<'_, PyList>) -> PyResult<Self> {
            if array.len() == 0 {
                return Err(PyErr::new::<PyTypeError, _>("Array must have at least one element"));
            }
            let nd = Self::get_dim(array);
            let shape = Self::compute_shape(array);
            let flat = Self::flatten(array)?;
            Ok(Np {
                arr: flat,
                nd,
                shape
            })
        }
        pub fn __str__(&self) -> String { // to string func
            // NumPy pads every element to the width of the longest one
            let w = self.arr.iter().map(|v| v.to_string().len()).max().unwrap_or(1);
            self.fmt(0, 0, w)
        }

        pub fn __repr__(&self) -> String {
            self.__str__()
        } // used in print
        pub fn __add__(&self, other: &Np) -> PyResult<Self> {//  adds 2 mats
            if self.shape != other.shape {
                return Err(PyErr::new::<PyTypeError, _>("mismatched shape"));
            }
            let mut n: Vec<i32> = Vec::new();
            for i in 0..self.arr.len() {
                n.push(self.arr[i] + other.arr[i]);
            }
            Ok(Self {
                arr: n,
                nd: self.nd,
                shape: self.shape.clone()
            })
        }
        /// multiplies 2 mats always gives a matrix
        pub fn __mul__(&self, other: &Np) -> PyResult<Self> {
            if self.shape != other.shape {
                return Err(PyErr::new::<PyTypeError, _>("mismatched shape"));
            }
            let mut n: Vec<i32> = Vec::new();
            for i in 0..self.arr.len() {
                n.push(self.arr[i] * other.arr[i])
            }
            Ok(Self {
                arr: n,
                nd: self.nd,
                shape: self.shape.clone()
            })
        }
        /// currently only for 1d or 2d arrays
        ///  vector multiplies 2 mats and give a scalar if both are singular or matrix otherwise
        pub fn __matmul__(&self, other: &Np, py:Python<'_>) -> PyResult<Py<PyAny>> {
            if self.nd > 2 || other.nd > 2 {
                return Err(PyErr::new::<PyTypeError, _>("Too many dimensions"));
            }

            if self.nd== 1&& 1 == other.nd && self.shape[0] == other.shape[0] {
                return self.matmul_1x1(other).into_py_any(py);
            }
            if self.shape[1] == other.shape[0]{
                return self.matmul_o(other).into_py_any(py);
            }
            Err(PyErr::new::<PyTypeError, _>("matrix multiplication failed"))
        }

        pub fn reshape(&mut self, new_shape:Vec<usize>) -> PyResult<()> {
            if new_shape.iter().product::<usize>() != self.shape.iter().product::<usize>() {
                return Err(PyErr::new::<PyTypeError, _>("reshape failed due to incompatible shapes"));
            }
            self.shape = new_shape;
            self.nd = self.shape.len();
            Ok(())

        }

    }

    impl Np {
        fn compute_shape(array: &Bound<'_, PyList>) -> Vec<usize> {
            let mut shape: Vec<usize> = Vec::new();
            let mut curr = array.clone().into_any();
            while let Ok(list) = curr.cast::<PyList>() {
                shape.push(list.len());
                match list.iter().next() {
                    Some(first) => curr = first,
                    None => break
                }
            }
            shape
        }
        fn get_dim(array: &Bound<'_, PyList>) -> usize {
            //* getting the number of dimensions of the list
            let mut nd = 0;
            let mut curr = array.clone().into_any();
            while let Ok(list) = curr.cast::<PyList>() {
                nd += 1;
                match list.iter().next() {
                    Some(first) => curr = first,
                    None => break
                }
            }
            nd
        }

        /// Recursively walks a nested Python list, appending each integer to `out`
        /// in row-major order. Errors if an element can't be converted to `i32`.
        fn flatten_into(obj: &Bound<'_, PyAny>, out: &mut Vec<i32>) -> PyResult<()> {
            match obj.cast::<PyList>() {          // `downcast` on PyO3 < 0.27
                Ok(list) => {
                    for item in list.iter() {
                        Self::flatten_into(&item, out)?;
                    }
                    Ok(())
                }
                Err(_) => {
                    out.push(obj.extract::<i32>()?);
                    Ok(())
                }
            }
        }
        /// Flattens a nested Python list into a new `Vec<i32>` using `flatten_into`.
        /// Note: does not check for ragged (uneven) lists.
        fn flatten(list: &Bound<'_, PyList>) -> PyResult<Vec<i32>> {
            let mut out = Vec::new();
            Self::flatten_into(list.as_any(), &mut out)?;
            Ok(out)
        }
        fn fmt(&self, dim: usize, start: usize, w: usize) -> String {
            let n = self.shape[dim];
            let stride: usize = self.shape[dim + 1..].iter().product();
            let last = dim + 1 == self.shape.len();

            let parts: Vec<String> = (0..n)
                .map(|i| {
                    let off = start + i * stride;
                    if last {
                        format!("{:>w$}", self.arr[off], w = w)
                    } else {
                        self.fmt(dim + 1, off, w)
                    }
                })
                .collect();

            if last {
                format!("[{}]", parts.join(" "))
            } else {
                // one newline per remaining dimension, indented by depth
                let sep = format!(
                    "{}{}",
                    "\n".repeat(self.shape.len() - dim - 1),
                    " ".repeat(dim + 1)
                );
                format!("[{}]", parts.join(&sep))
            }
        }
        fn matmul_1x1(&self,other: &Np) -> i32 {
            let mut sum = 0;
            for i in 0..self.arr.len() {
                sum += self.arr[i] * other.arr[i];
            }
            sum

        }

        fn matmul_o(&self,other: &Np) -> Self {
            let m = self.shape[0];   // rows of A
            let n = self.shape[1];   // cols of A (= rows of B)
            let p = other.shape[1];  // cols of B

            assert_eq!(n, other.shape[0], "inner dimensions must match");

            let mut ans = Vec::with_capacity(m * p);   // result is m x p
            for i in 0..m {
                for j in 0..p {
                    let mut sum = 0;
                    for k in 0..n {
                        sum += self.arr[i * n + k] * other.arr[k * p + j];
                    }
                    ans.push(sum);
                }
            }
            Np {
                arr:ans,
                shape:vec!{m,p},
                nd:2
            }
        }

    }

}



