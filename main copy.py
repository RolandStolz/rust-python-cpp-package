import rust_python_module as r_m
import c_python_module as c_m


def convert_c_to_rust(c_point: c_m.Point) -> r_m.Point:
    return r_m.Point(c_point.x, c_point.y)


class PythonPoint:
    x = 1
    y = 2


class PythonState:
    position = PythonPoint()
    orientation = 0
    velocity = 0
    time = 0


def main():
    # a = r_m.Point(1.0, 2.0)
    # r_m.print_point(a)

    # b = c_m.Point(1.0, 2.0)
    # r_m.print_point(convert_c_to_rust(b))
    # r_m.print_point_from_py(b)

    # c = PythonPoint()
    # r_m.print_point_from_py(c)


    # # py_state = PythonState()
    # # r_m.print_state_from_py(py_state)

    # print()
    # c_state = c_m.State(b, 0, 0, 0)
    # r_m.print_state_from_py(c_state)

    print()
    r_point = r_m.Point(1.0, 2.0)
    r_m.print_point(r_point)

    r_state = r_m.State(r_point, 0, 0, 0)
    r_m.print_state(r_state)


if __name__ == "__main__":
    main()
