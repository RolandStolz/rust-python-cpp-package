import rust_python_module as r_m
# import c_python_module as c_m
import cr_cpp_core_py as c_m


def main():
    # a = r_m.Point(1.0, 2.0)
    # r_m.print_point(a)

    b = c_m.Point(1.0, 2.0)
    r_m.print_point(b)

    state = c_m.State(b, 0, 0, 0)
    state.position = c_m.Point(3.0, 3.0)
    r_m.print_state(state)

    lanelet = c_m.create_dummy_lanelet()
    lanelet.id = 99

    print(lanelet.get_left()[0]._addr())
    print(hex(lanelet.get_left()[0]._addr()))

    r_m.print_lanelet(lanelet)
    r_m.print_lanelet(lanelet)


if __name__ == "__main__":
    main()
