use rustier::{
    Js, Repr,
    repr::{Field, Object},
};

#[derive(Js)]
#[js(case = "camelCase")]
struct User<T> {
    display_name: String,
    age: T,
}

#[derive(Js)]
struct Point {
    x: f64,
    y: f64,
}

#[test]
fn representations_are_types_and_fixed_elements_need_no_size_pass() {
    type UserRepr = Object<(Field<"displayName", String>, Field<"age", u8>)>;
    fn check<T: Js<Repr = Vec<Option<UserRepr>>>>() {}
    check::<Vec<Option<User<u8>>>>();
    assert_eq!(size_of::<UserRepr>(), 0);
    assert_eq!(UserRepr::BYTE_SIZE, None);
    assert_eq!(<Point as Js>::Repr::BYTE_SIZE, Some(16));
    let points = vec![Point { x: 1., y: 2. }, Point { x: 3., y: 4. }];
    assert_eq!(points.byte_size().unwrap(), 4 + 2 * 16);
}
