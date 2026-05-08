#[pyo3::pymodule]
pub mod rust_python_module {
    // use c_rust_module::{Point, State};
    use cpp_rust_module::cr::{Point, State, Lanelet};
    use pyo3::{PyErr, prelude::*};

    use crate::rust_module;

    /// Zero-copy borrow of a C `Point` living inside a Python object that
    /// exposes `.addr()` returning the raw pointer (as int).
    pub struct PointRef<'py>(&'py Point);

    impl<'py> FromPyObject<'_, 'py> for PointRef<'py> {
        type Error = PyErr;

        fn extract(obj: pyo3::Borrowed<'_, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
            // This returns Err(PyErr) (AttributeError) when the method addr() doesn't exist
            let addr: usize = obj.call_method0("addr")?.extract()?;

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
            let addr: usize = obj.call_method0("addr")?.extract()?;
            Ok(Self(unsafe { &*(addr as *const State) }))
        }
    }

    pub struct LaneletRef<'py>(&'py Lanelet);

    impl<'py> FromPyObject<'_, 'py> for LaneletRef<'py> {
        type Error = PyErr;

        fn extract(obj: pyo3::Borrowed<'_, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
            let addr: usize = obj.call_method0("addr")?.extract()?;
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
