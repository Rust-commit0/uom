//! Electric displacement field (base unit coulomb per square meter, m⁻² · A · s).
quantity! {
    #[doc =
    "Electric displacement field (base unit coulomb per square meter, m⁻² · A · s)."]
    quantity : ElectricDisplacementField; "electric displacement field"; #[doc =
    " Dimension of electric displacement field, L⁻²TI (base unit coulomb per square meter,"]
    #[doc = " m⁻² · A · s)."] dimension : ISQ < N2, Z0, P1, P1, Z0, Z0, Z0 >; units
    { @ coulomb_per_square_meter : prefix!(none); "C/m²", "coulomb per square meter",
    "coulombs per square meter"; @ coulomb_per_square_centimeter : prefix!(none) /
    prefix!(centi) / prefix!(centi); "C/cm²", "coulomb per square centimeter",
    "coulombs per square centimeter"; }
}
#[cfg(test)]
mod tests {
    storage_types! {
        use crate ::num::One; use crate ::si::electric_charge as q; use crate
        ::si::electric_displacement_field as d; use crate ::si::quantities::*; use crate
        ::si::area as a; use crate ::tests::Test; #[test] fn check_dimension() { let _ :
        ElectricDisplacementField < V > = ElectricCharge::new::< q::coulomb > (V::one())
        / Area::new::< a::square_meter > (V::one()); } #[test] fn check_units() { test::<
        q::coulomb, a::square_meter, d::coulomb_per_square_meter > (); test::<
        q::coulomb, a::square_centimeter, d::coulomb_per_square_centimeter > (); fn test
        < Q : q::Conversion < V >, A : a::Conversion < V >, D : d::Conversion < V >> () {
        Test::assert_approx_eq(& ElectricDisplacementField::new::< D > (V::one()), &
        (ElectricCharge::new::< Q > (V::one()) / Area::new::< A > (V::one()))); } }
    }
}
