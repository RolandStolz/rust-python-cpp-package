import rust_python_module as r_m
import c_python_module as c_m


def main():
    # a = r_m.Point(1.0, 2.0)
    # r_m.print_point(a)

    b = c_m.Point(1.0, 2.0)
    r_m.print_point(b)

    state = c_m.State(b, 0, 0, 0)
    r_m.print_state(state)


if __name__ == "__main__":
    main()
