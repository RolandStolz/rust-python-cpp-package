- pyo3-stub-gen does not work with the PointRef addr() trick
- the addr() trick also seemlessly works with autocxx created structs


### Remaining problem
- How do we ensure that the c++ core shared library is only built once and shared across all consuming packages??
- This might be really challenging