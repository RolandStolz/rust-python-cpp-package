use pyo3::{PyErr, exceptions::PyValueError, prelude::*};

fn check_python_type<'py>(
    obj: pyo3::Borrowed<'_, 'py, pyo3::PyAny>,
    expected_type_tag: &str,
) -> Result<usize, PyErr> {
    let addr: usize = obj.call_method0("_addr")?.extract()?;

    // Check null address
    if addr == 0 {
        return Err(PyValueError::new_err("null addr"));
    }

    // Check same tag provided in nanobind
    let call_result = obj.call_method0("_cr_type_tag")?;
    let type_tag: &str = call_result.extract()?;
    if type_tag != expected_type_tag {
        return Err(PyValueError::new_err(format!(
            "expected type '{}', got '{}'",
            expected_type_tag, type_tag
        )));
    }

    Ok(addr)
}

#[pyo3::pymodule]
pub mod rust_python_module {
    // use c_rust_module::{Point, State};
    use cpp_rust_module::cr::{Lanelet, Point, State};
    use pyo3::{PyErr, prelude::*};

    use crate::{py_module::check_python_type, rust_module};

    /// Zero-copy borrow of a C `Point` living inside a Python object that
    /// exposes `.addr()` returning the raw pointer (as int).
    pub struct PointRef<'py>(&'py Point);

    impl<'py> FromPyObject<'_, 'py> for PointRef<'py> {
        type Error = PyErr;

        fn extract(obj: pyo3::Borrowed<'_, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
            let addr = check_python_type(obj, "Point")?;

            // SAFETY: `addr` points to a `Point` inside a Python object whose
            // lifetime is at least 'py (pyo3 holds it for the call duration).
            // Python (CPython) keeps the object alive as long as someone holds a reference, and pyo3 holds one for the entire call.

            // addr as *const reinterprets the raw addr as a const pointer to a Point
            // &*() creates a const reference from the const pointer (dereferencing the pointer requires the unsafe!)
            Ok(Self(unsafe { &*(addr as *const Point) }))
        }
    }

    // When this would be violated (from claude):
    //   - Stashing the &Point somewhere that outlives the call (you can't — 'py prevents it; the borrow checker stops you).
    //   - The Python object being deallocated mid-call. Can't happen for an argument under normal pyo3 usage.
    //   - The C side moving the Point (e.g., reallocating into a different buffer). Doesn't apply here because it's embedded in the Python
    //   object's allocation, but would matter if addr() returned a pointer into a Vec-like container that could resize.
    //   - Threads: another thread freeing/mutating the underlying object without holding the GIL. Standard pyo3 model says the GIL serializes
    //   this, so it's fine.

    pub struct StateRef<'py>(&'py State);

    impl<'py> FromPyObject<'_, 'py> for StateRef<'py> {
        type Error = PyErr;

        fn extract(obj: pyo3::Borrowed<'_, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
            let addr = check_python_type(obj, "State")?;
            Ok(Self(unsafe { &*(addr as *const State) }))
        }
    }

    pub struct LaneletRef<'py>(&'py Lanelet);

    impl<'py> FromPyObject<'_, 'py> for LaneletRef<'py> {
        type Error = PyErr;

        fn extract(obj: pyo3::Borrowed<'_, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
            let addr = check_python_type(obj, "Lanelet")?;
            Ok(Self(unsafe { &*(addr as *const Lanelet) }))
        }
    }

    #[pyfunction]
    pub fn print_point(point: PointRef<'_>) {
        // Just calls the rust api
        rust_module::print_point(point.0);
    }

    #[pyfunction]
    pub fn print_state(state: StateRef<'_>) {
        rust_module::print_state(state.0);
    }

    #[pyfunction]
    pub fn print_lanelet(lanelet: LaneletRef<'_>) {
        rust_module::print_lanelet(lanelet.0);
    }
}
