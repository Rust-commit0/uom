//! Molality (base unit mole per kilogram, kg⁻¹ · mol).
quantity! {
    #[doc = " Molality (base unit mole per kilogram, kg⁻¹ · mol)."] quantity :
    Molality; "molality"; #[doc =
    " Dimension of molality, M⁻¹N (base unit mole per kilogram, kg⁻¹ · mol)."]
    dimension : ISQ < Z0, N1, Z0, Z0, Z0, P1, Z0 >; kind : dyn crate
    ::si::marker::ConstituentConcentrationKind; units { @ mole_per_kilogram :
    prefix!(none); "mol/kg", "mole per kilogram", "moles per kilogram"; }
}
#[cfg(test)]
mod tests {
    storage_types! {
        use crate ::num::One; use crate ::si::amount_of_substance as aos; use crate
        ::si::mass as m; use crate ::si::molality as mol; use crate ::si::quantities::*;
        use crate ::tests::Test; #[test] fn check_dimension() { let _ : Molality < V > =
        (AmountOfSubstance::new::< aos::mole > (V::one()) / Mass::new::< m::kilogram >
        (V::one())).into(); } #[test] fn check_units() { test::< aos::mole, m::kilogram,
        mol::mole_per_kilogram > (); fn test < AOS : aos::Conversion < V >, M :
        m::Conversion < V >, MOL : mol::Conversion < V >> () { Test::assert_approx_eq(&
        Molality::new::< MOL > (V::one()), & (AmountOfSubstance::new::< AOS > (V::one())
        / Mass::new::< M > (V::one())).into()); } }
    }
}
