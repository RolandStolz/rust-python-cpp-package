#[pyo3::pymodule]
pub mod rust_python_module {
    use std::sync::{Arc, Mutex};

    use c_rust_module::{Point, State};
    use pyo3::{PyErr, PyResult, prelude::*, pymethods};

    //  -- Point --
    #[pyclass]
    #[pyo3(name = "Point")]
    #[derive(Clone)]
    pub struct PointWrapper(Arc<Mutex<Point>>);

    #[pymethods]
    impl PointWrapper {
        #[new]
        fn __new__(x: f64, y: f64) -> PyResult<Self> {
            println!("PointWrapper constructor");
            Ok(Self(Arc::new(Mutex::new(Point { x, y }))))
        }
    }

    // Note: this approach is nice, because it is rather general, but it has a lot of copies!
    pub struct PyPointArg(Point);
    impl<'py> FromPyObject<'_, 'py> for PyPointArg {
        type Error = PyErr;

        fn extract(obj: pyo3::Borrowed<'_, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
            println!("[copy] PyPointArg::extract from {}", obj.get_type().name()?);
            let x: f64 = obj.getattr("x")?.extract()?;
            let y: f64 = obj.getattr("y")?.extract()?;
            Ok(Self(Point { x, y }))
        }
    }

    #[pyfunction]
    pub fn print_point(point: &PointWrapper) {
        let point = point.0.lock().unwrap();
        println!("from fn print_point: ({}, {})", point.x, point.y);
    }

    #[pyfunction]
    pub fn print_point_from_py(point: PyPointArg) {
        println!("from fn print_point: ({}, {})", point.0.x, point.0.y);
    }

    // -- State --

    #[pyclass]
    #[pyo3(name = "State")]
    #[derive(Clone)]
    pub struct StateWrapper(Arc<Mutex<State>>);

    #[pymethods]
    impl StateWrapper {
        #[new]
        fn __new__(
            position: PointWrapper,
            orientation: f64,
            velocity: f64,
            time: usize,
        ) -> PyResult<Self> {
            println!("StateWrapper constructor");
            Ok(Self(Arc::new(Mutex::new(State {
                position: *position.0.lock().unwrap(),
                orientation,
                velocity,
                time,
            }))))
        }
    }

    // Note: this approach is nice, because it is rather general, but it has a lot of copies!
    pub struct PyStateArg(State);
    impl<'py> FromPyObject<'_, 'py> for PyStateArg {
        type Error = PyErr;

        // fn extract(obj: pyo3::Borrowed<'_, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
        fn extract(obj: pyo3::Borrowed<'_, 'py, pyo3::PyAny>) -> Result<Self, Self::Error> {
            println!("[copy] PyStateArg::extract from {}", obj.get_type().name()?);
            let position: PyPointArg = obj.getattr("position")?.extract()?;
            let orientation: f64 = obj.getattr("orientation")?.extract()?;
            let velocity: f64 = obj.getattr("velocity")?.extract()?;
            let time: usize = obj.getattr("time")?.extract()?;
            Ok(Self(State {
                position: position.0,
                orientation,
                velocity,
                time,
            }))
        }
    }

    #[pyfunction]
    pub fn print_state(state: &StateWrapper) {
        let state = state.0.lock().unwrap();
        println!(
            "from fn print_state: position=({}, {}), orientation={}, velocity={}, time={}",
            state.position.x, state.position.y, state.orientation, state.velocity, state.time
        );
    }

    #[pyfunction]
    pub fn print_state_from_py(point: PyStateArg) {
        println!(
            "from fn print_state: position=({}, {}), orientation={}, velocity={}, time={}",
            point.0.position.x,
            point.0.position.y,
            point.0.orientation,
            point.0.velocity,
            point.0.time
        );
    }
}
