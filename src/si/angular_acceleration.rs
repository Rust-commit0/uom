//! Angular acceleration (base unit radian per second squared, s⁻²).
quantity! {
    #[doc = " Angular acceleration (base unit radian per second squared, s⁻²)."]
    quantity : AngularAcceleration; "angular acceleration"; #[doc =
    " Dimension of angular acceleration, T⁻² (base unit radian per second squared, s⁻²)."]
    dimension : ISQ < Z0, Z0, N2, Z0, Z0, Z0, Z0 >; kind : dyn crate
    ::si::marker::AngleKind; units { #[doc = " Derived unit of angular acceleration."] @
    radian_per_second_squared : 1.0; "rad/s²", "radian per second squared",
    "radians per second squared"; @ degree_per_second_squared :
    1.745_329_251_994_329_5_E-2; "°/s²", "degree per second squared",
    "degrees per second squared"; }
}
#[cfg(test)]
mod tests {
    storage_types! {
        use crate ::si::angle as a; use crate ::si::angular_acceleration as aa; use crate
        ::si::quantities::*; use crate ::si::time as t; use crate ::tests::Test; use
        crate ::num::One; #[test] fn check_units() { test::< a::radian, t::second,
        aa::radian_per_second_squared > (); test::< a::degree, t::second,
        aa::degree_per_second_squared > (); fn test < A : a::Conversion < V >, T :
        t::Conversion < V >, R : aa::Conversion < V >> () { let square_second =
        Time::new::< T > (V::one()) * Time::new::< T > (V::one());
        Test::assert_approx_eq(& AngularAcceleration::new::< R > (V::one()), &
        (Angle::new::< A > (V::one()) / square_second).into()); } }
    }
}
