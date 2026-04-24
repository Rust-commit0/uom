/// Macro to implement a [system of quantities](https://jcgm.bipm.org/vim/en/1.3.html).
///
/// * `$quantities_attr`: System of quantities attributes. Generally used to set documentation
///   comments for the system of quantities.
/// * `$quantities`: Name of the system of quantities (e.g. `ISQ`).
/// * `$name_attr`: Base quantity attributes. Generally used to set documentation comments for base
///   units.
/// * `$name`: Name of the base quantities for the system of quantities (e.g. `length`, `mass`,
///   ...). Note that this name must match the module name of the quantity.
/// * `$unit`: Base unit of the quantity (e.g. `meter`, `kilogram`).
/// * `$symbol`: Dimension symbol of the quantity.
/// * `$units_attr`: System of units attributes. Generally used to set documentation comments for
///   the system of units.
/// * `$units`: Name of the system of units (e.g. `SI`).
/// * `$module`: Module name of the quantity. When prefixed by the `mod` keyword the module must
///   already be defined with the `#[macro_use]` attribute. A `#[macro_use] pub mod $module;`
///   statement is generated if this variable is not prefixed by the `mod` keyword.
/// * `$quantity`: Quantity name (e.g. `Length`, `Mass`, ...).
///
/// An example invocation is given below for a meter-kilogram-second system. The `#[macro_use]`
/// attribute must be used when including the `uom` crate to make the `system!` macro available.
///
/// ```
/// #[macro_use]
/// extern crate uom;
///
/// # fn main() { }
/// # mod mks {
/// #     #[macro_use]
/// #     mod length {
/// #         quantity! {
/// #             /// Length (base unit meter, m).
/// #             quantity: Length; "length";
/// #             /// Length dimension, m.
/// #             dimension: Q<P1 /*length*/, Z0 /*mass*/, Z0 /*time*/>;
/// #             units {
/// #                 @meter: 1.0E0; "m", "meter", "meters";
/// #                 @foot: 3.048E-1; "ft", "foot", "feet";
/// #             }
/// #         }
/// #     }
/// #     #[macro_use]
/// #     mod mass {
/// #         quantity! {
/// #             /// Mass (base unit kilogram, kg).
/// #             quantity: Mass; "mass";
/// #             /// Mass dimension, kg.
/// #             dimension: Q<Z0 /*length*/, P1 /*mass*/, Z0 /*time*/>;
/// #             units {
/// #                 @kilogram: 1.0; "kg", "kilogram", "kilograms";
/// #             }
/// #         }
/// #     }
/// #     #[macro_use]
/// #     mod time {
/// #         quantity! {
/// #             /// Time (base unit second, s).
/// #             quantity: Time; "time";
/// #             /// Time dimension, s.
/// #             dimension: Q<Z0 /*length*/, Z0 /*mass*/, P1 /*time*/>;
/// #             units {
/// #                 @second: 1.0; "s", "second", "seconds";
/// #             }
/// #         }
/// #     }
/// system! {
///     /// System of quantities, Q.
///     quantities: Q {
///         length: meter, L;
///         mass: kilogram, M;
///         time: second, T;
///     }
///     /// System of units, U.
///     units: U {
///         mod length::Length,
///         mod mass::Mass,
///         mod time::Time,
///     }
/// }
/// #     mod f32 {
/// #         Q!(crate::mks, f32/*, (centimeter, gram, second)*/);
/// #     }
/// # }
/// ```
#[macro_export]
macro_rules! system {
    (
        $(#[$quantities_attr:meta])* quantities : $quantities:ident {
        $($(#[$name_attr:meta])* $name:ident : $unit:ident, $symbol:ident;)+ }
        $(#[$units_attr:meta])* units : $units:ident { $($module:ident
        ::$quantity:ident,)+ }
    ) => {
        $(#[macro_use] pub mod $module;)+ system! { $(#[$quantities_attr])* quantities :
        $quantities { $($(#[$name_attr])* $name : $unit, $symbol;)+ } $(#[$units_attr])*
        units : $units { $(mod $module ::$quantity,)+ } }
    };
    (
        $(#[$quantities_attr:meta])* quantities : $quantities:ident {
        $($(#[$name_attr:meta])* $name:ident : $unit:ident, $symbol:ident;)+ }
        $(#[$units_attr:meta])* units : $units:ident { $(mod $module:ident
        ::$quantity:ident,)+ }
    ) => {
        #[doc =
        " Marker trait to express the dependence of a [quantity][quantity] on the"] #[doc
        =
        " [base quantities][base] of a [system of quantities][quantities] as a product of powers"]
        #[doc =
        " of factors corresponding to the base quantities, omitting any numerical factor."]
        #[doc = ""] #[doc = " * <https://jcgm.bipm.org/vim/en/1.7.html>"] #[doc = ""]
        #[doc = " [quantity]: https://jcgm.bipm.org/vim/en/1.1.html"] #[doc =
        " [base]: https://jcgm.bipm.org/vim/en/1.4.html"] #[doc =
        " [quantities]: https://jcgm.bipm.org/vim/en/1.3.html"] pub trait Dimension :
        Send + Sync + Unpin + $crate::lib::panic::RefUnwindSafe +
        $crate::lib::panic::UnwindSafe { $($(#[$name_attr])* #[doc = ""] #[doc =
        " Quantity dimension."] type $symbol : $crate::typenum::Integer;)+ #[doc =
        " [Kind](https://jcgm.bipm.org/vim/en/1.2.html) of the quantity. Quantities of the"]
        #[doc = " same dimension but differing kinds are not comparable."] type Kind : ?
        Sized; } #[doc =
        " Marker trait to identify a [system of units][units] based on a set of [base units][base]"]
        #[doc = " of a [system of quantities][quantities]."] #[doc = ""] #[doc =
        " ## Generic Parameters"] #[doc =
        " * `V`: Underlying storage type trait is implemented for."] #[doc = ""] #[doc =
        " [units]: https://jcgm.bipm.org/vim/en/1.13.html"] #[doc =
        " [base]: https://jcgm.bipm.org/vim/en/1.10.html"] #[doc =
        " [quantities]: https://jcgm.bipm.org/vim/en/1.3.html"] pub trait Units < V >:
        Send + Sync + Unpin + $crate::lib::panic::RefUnwindSafe +
        $crate::lib::panic::UnwindSafe where V : $crate::Conversion < V >, {
        $($(#[$name_attr])* #[doc = ""] #[doc = " Base unit."]
        #[allow(non_camel_case_types)] type $name : Unit + $crate::Conversion < V, T =
        V::T >;)+ } #[doc =
        " Trait to identify [measurement units][measurement] of individual"] #[doc =
        " [quantities][quantity]."] #[doc = ""] #[doc =
        " [measurement]: https://jcgm.bipm.org/vim/en/1.9.html"] #[doc =
        " [quantity]: https://jcgm.bipm.org/vim/en/1.1.html"] pub trait Unit : Copy {
        #[doc = " Unit abbreviation."] #[must_use = "method returns a static value"] fn
        abbreviation() -> &'static str; #[doc = " Unit singular description."] #[must_use
        = "method returns a static value"] fn singular() -> &'static str; #[doc =
        " Unit plural description."] #[must_use = "method returns a static value"] fn
        plural() -> &'static str; } #[doc =
        " Property of a phenomenon, body or substance, where the property has a magnitude that"]
        #[doc = " can be expressed as a number and a reference."] #[doc = ""] #[doc =
        " The preferred method of creating a `Quantity` instance is to use the `new` constructor"]
        #[doc =
        " which is generic over the input unit and accepts the input value as it's only"]
        #[doc = " parameter."] #[doc = ""] #[doc = doc_example!()] #[doc =
        " # use uom::si::f32::*;"] #[doc = " # use uom::si::length::meter;"] #[doc =
        " // Create a length of 1 meter."] #[doc = " let l = Length::new::<meter>(1.0);"]
        #[doc = " ```"] #[doc = ""] #[doc =
        " `Quantity` fields are public to allow for the creation of `const` values and instances"]
        #[doc =
        " of non-named `Quantity`s. This functionality will be deprecated and subsequently removed"]
        #[doc =
        " once the [`const fn`](https://github.com/rust-lang/rust/issues/24111) feature is"]
        #[doc = " stabilized."] #[doc = ""] #[doc = doc_example!()] #[doc =
        " # use uom::si::{Quantity, ISQ, SI};"] #[doc = " # use uom::si::f32::*;"] #[doc
        = " # use uom::lib::marker::PhantomData;"] #[doc =
        " # use uom::typenum::{P2, Z0};"] #[doc =
        " // Create a `const` length of 1 meter."] #[doc =
        " const L: Length = Length { dimension: PhantomData, units: PhantomData, value: 1.0, };"]
        #[doc =
        " // Create a `const` area of 1 square meter explicitly without using the `Area` alias."]
        #[doc = " const A: Quantity<ISQ<P2, Z0, Z0, Z0, Z0, Z0, Z0>, SI<f32>, f32> ="]
        #[doc =
        "     Quantity { dimension: PhantomData, units: PhantomData, value: 1.0, };"]
        #[doc = " ```"] #[doc = ""] #[doc =
        " Using units for the wrong quantity will cause a compile error:"] #[doc = ""]
        #[doc = doc_example!("compile_fail")] #[doc = " # use uom::si::f32::*;"] #[doc =
        " # use uom::si::time::second;"] #[doc =
        " // error[E0277]: the trait bound `second: length::Unit` is not satisfied"]
        #[doc = " let l = Length::new::<second>(1.0);"] #[doc = " ```"] #[doc = ""] #[doc
        = " Mixing quantities will also cause a compile error:"] #[doc = ""] #[doc =
        doc_example!("compile_fail")] #[doc = " # use uom::si::f32::*;"] #[doc =
        " # use uom::si::length::meter;"] #[doc = " # use uom::si::time::second;"] #[doc
        = " // error[E0308]: mismatched types"] #[doc =
        " let r = Length::new::<meter>(1.0) + Time::new::<second>(1.0);"] #[doc = " ```"]
        #[doc = ""] #[doc = doc_example!("compile_fail")] #[doc =
        " # use uom::si::f32::*;"] #[doc = " # use uom::si::length::meter;"] #[doc =
        " # use uom::si::time::second;"] #[doc = " // error[E0308]: mismatched types"]
        #[doc =
        " let v: Velocity = Length::new::<meter>(1.0) * Time::new::<second>(1.0);"] #[doc
        = " ```"] #[doc = ""] #[doc = " * <https://jcgm.bipm.org/vim/en/1.1.html>"] #[doc
        = ""] #[doc = " ## Generic Parameters"] #[doc =
        " * `D`: Quantity dimension. See [`Dimension`]."] #[doc =
        " * `U`: Quantity base units. See [`Units`]."] #[doc =
        " * `V`: Quantity value underlying storage type."] #[repr(transparent)] pub
        struct Quantity < D, U, V > where D : Dimension + ? Sized, U : Units < V > + ?
        Sized, V : $crate::num::Num + $crate::Conversion < V >, { #[doc =
        " Quantity dimension. See [`Dimension`]."] pub dimension :
        $crate::lib::marker::PhantomData < D >, #[doc =
        " Quantity base units. See [`Units`]."] pub units :
        $crate::lib::marker::PhantomData < U >, #[doc =
        " Quantity value stored in the base units for the quantity."] pub value : V, }
        type DN < N > = dyn Dimension <$($symbol = N,)+ Kind = dyn $crate::Kind >; #[doc
        =
        " Type alias for [dimension one][one] for which all the exponents of the factors"]
        #[doc = " corresponding to the [base quantities][base] are zero."] #[doc = ""]
        #[doc = " [one]: https://jcgm.bipm.org/vim/en/1.8.html"] #[doc =
        " [base]: https://jcgm.bipm.org/vim/en/1.4.html"] #[allow(dead_code)] pub type
        DimensionOne = DN <$crate::typenum::Z0 >; $(#[$quantities_attr])* pub type
        $quantities <$($symbol,)+ K = dyn $crate::Kind > = dyn Dimension <$($symbol =
        $symbol,)+ Kind = K >; $(#[$units_attr])* #[doc = ""] #[doc =
        " ## Generic Parameters"] #[doc = " * `V`: Underlying storage type."]
        #[allow(unused_qualifications)] pub type $units < V > = dyn Units < V, $($name =
        $name ::$unit),+>; #[doc = " Convert a value from base units to the given unit."]
        #[doc = ""] #[doc = " ## Generic Parameters"] #[doc = " * `D`: Dimension."] #[doc
        = " * `U`: Base units."] #[doc = " * `V`: Value underlying storage type."] #[doc
        = " * `N`: Unit."] #[inline(always)] fn from_base < D, U, V, N > (v : & V) -> V
        where D : Dimension + ? Sized, U : Units < V > + ? Sized, V : $crate::Conversion
        < V >, N : $crate::Conversion < V, T = V::T >, { use $crate::typenum::Integer;
        use $crate:: { Conversion, ConversionFactor }; let v = v.conversion(); let n_coef
        = N::coefficient(); let f = V::coefficient() $(* U::$name ::coefficient()
        .powi(D::$symbol ::to_i32()))+; let n_cons =
        N::constant($crate::ConstantOp::Sub); if n_coef < f { (v * (f / n_coef) - n_cons)
        .value() } else { (v / (n_coef / f) - n_cons).value() } } #[doc =
        " Convert a value from the given unit to base units."] #[doc = ""] #[doc =
        " ## Generic Parameters"] #[doc = " * `D`: Dimension."] #[doc =
        " * `U`: Base units."] #[doc = " * `V`: Value underlying storage type."] #[doc =
        " * `N`: Unit."] #[inline(always)] fn to_base < D, U, V, N > (v : & V) -> V where
        D : Dimension + ? Sized, U : Units < V > + ? Sized, V : $crate::Conversion < V >,
        N : $crate::Conversion < V, T = V::T >, { use $crate::typenum::Integer; use
        $crate:: { Conversion, ConversionFactor }; let v = v.conversion(); let n_coef =
        N::coefficient(); let f = V::coefficient() $(* U::$name ::coefficient()
        .powi(D::$symbol ::to_i32()))+; let n_cons =
        N::constant($crate::ConstantOp::Add); if n_coef >= f { ((v + n_cons) * (n_coef /
        f)).value() } else { (((v + n_cons) * n_coef) / f).value() } } autoconvert_test!
        { #[doc = " Convert a value from one set of base units to a second."] #[doc = ""]
        #[doc = " ## Generic Parameters"] #[doc = " * `D`: Dimension."] #[doc =
        " * `Ul`: Base units for left quantity."] #[doc =
        " * `Ur`: Base units for right quantity."] #[doc =
        " * `V`: Value underlying storage type."] #[allow(dead_code)] #[inline(always)]
        fn change_base < D, Ul, Ur, V > (v : & V) -> V where D : Dimension + ? Sized, Ul
        : Units < V > + ? Sized, Ur : Units < V > + ? Sized, V : $crate::Conversion < V >
        + $crate::lib::ops::Mul < V, Output = V >, { use $crate::typenum::Integer; use
        $crate:: { Conversion, ConversionFactor }; (v.conversion() $(* Ur::$name
        ::coefficient().powi(D::$symbol ::to_i32()) / Ul::$name ::coefficient()
        .powi(D::$symbol ::to_i32()))+).value() } } #[doc(hidden)] macro_rules! impl_ops
        { ($AddSubTrait : ident, $addsub_fun : ident, $addsub_op : tt, $AddSubAssignTrait
        : ident, $addsubassign_fun : ident, $addsubassign_op : tt, $AddSubAlias : ident,
        $MulDivTrait : ident, $muldiv_fun : ident, $muldiv_op : tt, $MulDivAssignTrait :
        ident, $muldivassign_fun : ident, $muldivassign_op : tt, $Mod : ident) => {
        autoconvert! { impl < D, Ul, Ur, V > $crate::lib::ops::$AddSubTrait < Quantity <
        D, Ur, V >> for Quantity < D, Ul, V > where D : Dimension + ? Sized, D::Kind :
        $crate::marker::$AddSubTrait, Ul : Units < V > + ? Sized, Ur : Units < V > + ?
        Sized, V : $crate::num::Num + $crate::Conversion < V >, { type Output = Quantity
        < D, Ul, V >; #[inline(always)] fn $addsub_fun (self, rhs : Quantity < D, Ur, V
        >) -> Self::Output { Quantity { dimension : $crate::lib::marker::PhantomData,
        units : $crate::lib::marker::PhantomData, value : self.value $addsub_op
        change_base::< D, Ul, Ur, V > (& rhs.value), } } } } not_autoconvert! { impl < D,
        U, V > $crate::lib::ops::$AddSubTrait for Quantity < D, U, V > where D :
        Dimension + ? Sized, D::Kind : $crate::marker::$AddSubTrait, U : Units < V > + ?
        Sized, V : $crate::num::Num + $crate::Conversion < V >, { type Output = Self;
        #[inline(always)] fn $addsub_fun (self, rhs : Self) -> Self::Output { Quantity {
        dimension : $crate::lib::marker::PhantomData, units :
        $crate::lib::marker::PhantomData, value : self.value $addsub_op rhs.value, } } }
        } autoconvert! { impl < D, Ul, Ur, V > $crate::lib::ops::$AddSubAssignTrait <
        Quantity < D, Ur, V >> for Quantity < D, Ul, V > where D : Dimension + ? Sized,
        D::Kind : $crate::marker::$AddSubAssignTrait, Ul : Units < V > + ? Sized, Ur :
        Units < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V > +
        $crate::lib::ops::$AddSubAssignTrait < V >, { #[inline(always)] fn
        $addsubassign_fun (& mut self, rhs : Quantity < D, Ur, V >) { self.value
        $addsubassign_op change_base::< D, Ul, Ur, V > (& rhs.value); } } }
        not_autoconvert! { impl < D, U, V > $crate::lib::ops::$AddSubAssignTrait for
        Quantity < D, U, V > where D : Dimension + ? Sized, D::Kind :
        $crate::marker::$AddSubAssignTrait, U : Units < V > + ? Sized, V :
        $crate::num::Num + $crate::Conversion < V > +
        $crate::lib::ops::$AddSubAssignTrait < V >, { #[inline(always)] fn
        $addsubassign_fun (& mut self, rhs : Self) { self.value $addsubassign_op rhs
        .value; } } } autoconvert! { impl < Dl, Dr, Ul, Ur, V >
        $crate::lib::ops::$MulDivTrait < Quantity < Dr, Ur, V >> for Quantity < Dl, Ul, V
        > where Dl : Dimension + ? Sized, $(Dl::$symbol : $crate::lib::ops::$AddSubTrait
        < Dr::$symbol >, < Dl::$symbol as $crate::lib::ops::$AddSubTrait < Dr::$symbol
        >>::Output : $crate::typenum::Integer,)+ Dl::Kind : $crate::marker::$MulDivTrait,
        Dr : Dimension + ? Sized, Dr::Kind : $crate::marker::$MulDivTrait, Ul : Units < V
        > + ? Sized, Ur : Units < V > + ? Sized, V : $crate::num::Num +
        $crate::Conversion < V > + $crate::lib::ops::$MulDivTrait < V >, { type Output =
        Quantity < $quantities <$($crate::typenum::$AddSubAlias < Dl::$symbol,
        Dr::$symbol >,)+>, Ul, V >; #[inline(always)] fn $muldiv_fun (self, rhs :
        Quantity < Dr, Ur, V >) -> Self::Output { Quantity { dimension :
        $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData, value
        : self.value $muldiv_op change_base::< Dr, Ul, Ur, V > (& rhs.value), } } } }
        not_autoconvert! { impl < Dl, Dr, U, V > $crate::lib::ops::$MulDivTrait <
        Quantity < Dr, U, V >> for Quantity < Dl, U, V > where Dl : Dimension + ? Sized,
        $(Dl::$symbol : $crate::lib::ops::$AddSubTrait < Dr::$symbol >, < Dl::$symbol as
        $crate::lib::ops::$AddSubTrait < Dr::$symbol >>::Output :
        $crate::typenum::Integer,)+ Dl::Kind : $crate::marker::$MulDivTrait, Dr :
        Dimension + ? Sized, Dr::Kind : $crate::marker::$MulDivTrait, U : Units < V > + ?
        Sized, V : $crate::num::Num + $crate::Conversion < V > +
        $crate::lib::ops::$MulDivTrait < V >, { type Output = Quantity < $quantities
        <$($crate::typenum::$AddSubAlias < Dl::$symbol, Dr::$symbol >,)+>, U, V >;
        #[inline(always)] fn $muldiv_fun (self, rhs : Quantity < Dr, U, V >) ->
        Self::Output { Quantity { dimension : $crate::lib::marker::PhantomData, units :
        $crate::lib::marker::PhantomData, value : self.value $muldiv_op rhs.value, } } }
        } impl < D, U, V > $crate::lib::ops::$MulDivTrait < V > for Quantity < D, U, V >
        where D : Dimension + ? Sized, D::Kind : $crate::marker::$MulDivTrait, U : Units
        < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V >, { type Output =
        Quantity < D, U, V >; #[inline(always)] fn $muldiv_fun (self, rhs : V) ->
        Self::Output { Quantity { dimension : $crate::lib::marker::PhantomData, units :
        $crate::lib::marker::PhantomData, value : self.value $muldiv_op rhs, } } } impl <
        D, U, V > $crate::lib::ops::$MulDivAssignTrait < V > for Quantity < D, U, V >
        where D : Dimension + ? Sized, D::Kind : $crate::marker::$MulDivAssignTrait, U :
        Units < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V > +
        $crate::lib::ops::$MulDivAssignTrait < V >, { #[inline(always)] fn
        $muldivassign_fun (& mut self, rhs : V) { self.value $muldivassign_op rhs; } }
        #[doc(hidden)] mod $Mod { storage_types! { use super::super::*; impl < D, U >
        $crate::lib::ops::$MulDivTrait < Quantity < D, U, V >> for V where D : Dimension
        + ? Sized, D::Kind : $crate::marker::$MulDivTrait, U : Units < V > + ? Sized,
        $($crate::typenum::Z0 : $crate::lib::ops::$AddSubTrait < D::$symbol >,
        <$crate::typenum::Z0 as $crate::lib::ops::$AddSubTrait < D::$symbol >>::Output :
        $crate::typenum::Integer,)+ { type Output = Quantity < $quantities <
        $($crate::typenum::$AddSubAlias < $crate::typenum::Z0, D::$symbol >,)+ D::Kind >,
        U, V >; #[inline(always)] fn $muldiv_fun (self, rhs : Quantity < D, U, V >) ->
        Self::Output { Quantity { dimension : $crate::lib::marker::PhantomData, units :
        $crate::lib::marker::PhantomData, value : self $muldiv_op rhs.value, } } } } } };
        } impl_ops!(Add, add, +, AddAssign, add_assign, +=, Sum, Mul, mul, *, MulAssign,
        mul_assign, *=, add_mul); impl_ops!(Sub, sub, -, SubAssign, sub_assign, -=, Diff,
        Div, div, /, DivAssign, div_assign, /=, sub_div); impl < D, U, V > Quantity < D,
        U, V > where D : Dimension + ? Sized, U : Units < V > + ? Sized, V :
        $crate::num::Num + $crate::Conversion < V >, { #[doc =
        " Returns the floating point category of the number. If only one property is"]
        #[doc =
        " going to be tested, it is generally faster to use the specific predicate"]
        #[doc = " instead."] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn classify(self) -> $crate::lib::num::FpCategory where V :
        $crate::num::Float, { self.value.classify() } std! { autoconvert! { #[doc =
        " Calculates the length of the hypotenuse of a right-angle triangle given the legs."]
        #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn hypot < Ur > (self, other : Quantity < D, Ur, V >) ->
        Self where V : $crate::num::Float, Ur : Units < V > + ? Sized, { Self { dimension
        : $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData,
        value : self.value.hypot(change_base::< D, U, Ur, V > (& other.value)), } } }
        not_autoconvert! { #[doc =
        " Calculates the length of the hypotenuse of a right-angle triangle given the legs."]
        #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn hypot(self, other : Self) -> Self where V :
        $crate::num::Float, { Self { dimension : $crate::lib::marker::PhantomData, units
        : $crate::lib::marker::PhantomData, value : self.value.hypot(other.value), } } }
        } #[doc =
        " Computes the absolute value of `self`. Returns `NAN` if the quantity is"] #[doc
        = " `NAN`."] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn abs(self) -> Self where V : $crate::num::Signed, {
        Quantity { dimension : $crate::lib::marker::PhantomData, units :
        $crate::lib::marker::PhantomData, value : self.value.abs(), } } #[doc =
        " Returns a quantity that represents the sign of `self`."] #[doc = ""] #[doc =
        " * `1.0` of the base unit if the number is positive, `+0.0`, or `INFINITY`."]
        #[doc = " * `-1.0` of the base unit if the number is negative, `-0.0`, or"] #[doc
        = "   `NEG_INFINITY`."] #[doc = " * `NAN` if the number is `NAN`."] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn signum(self) -> Self where V : $crate::num::Signed, {
        Quantity { dimension : $crate::lib::marker::PhantomData, units :
        $crate::lib::marker::PhantomData, value : self.value.signum(), } } #[doc =
        " Returns `true` if `self`'s sign bit is positive, including `+0.0` and"] #[doc =
        " `INFINITY`."] #[cfg_attr(clippy, allow(clippy::wrong_self_convention))]
        #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn is_sign_positive(self) -> bool where V :
        $crate::num::Float, { self.value.is_sign_positive() } #[doc =
        " Returns `true` if `self`'s sign is negative, including `-0.0` and"] #[doc =
        " `NEG_INFINITY`."] #[cfg_attr(clippy, allow(clippy::wrong_self_convention))]
        #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn is_sign_negative(self) -> bool where V :
        $crate::num::Float, { self.value.is_sign_negative() } #[doc =
        " Takes the reciprocal (inverse) of a number, `1/x`."] #[doc = ""] #[doc =
        doc_example!()] #[doc = " # use uom::si::f32::*;"] #[doc =
        " # use uom::si::time::second;"] #[doc =
        " let f: Frequency = Time::new::<second>(1.0).recip();"] #[doc = " ```"]
        #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn recip(self) -> Quantity <$quantities
        <$($crate::typenum::Negate < D::$symbol >),+>, U, V > where $(D::$symbol :
        $crate::lib::ops::Neg, < D::$symbol as $crate::lib::ops::Neg >::Output :
        $crate::typenum::Integer,)+ D::Kind : $crate::marker::Div, V :
        $crate::num::Float, { Quantity { dimension : $crate::lib::marker::PhantomData,
        units : $crate::lib::marker::PhantomData, value : self.value.recip(), } } #[doc =
        " Returns the maximum of the two quantities."] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn max(self, other : Self) -> Self where V :
        $crate::num::Float, { Quantity { dimension : $crate::lib::marker::PhantomData,
        units : $crate::lib::marker::PhantomData, value : self.value.max(other.value), }
        } #[doc = " Returns the minimum of the two quantities."] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn min(self, other : Self) -> Self where V :
        $crate::num::Float, { Quantity { dimension : $crate::lib::marker::PhantomData,
        units : $crate::lib::marker::PhantomData, value : self.value.min(other.value), }
        } } mod float { storage_types! { types : Float, Complex; use super::super::*;
        impl < D, U > Quantity < D, U, V > where D : Dimension + ? Sized, U : Units < V >
        + ? Sized, { #[doc =
        " Returns `true` if this value is `NAN` and `false` otherwise."]
        #[cfg_attr(clippy, allow(clippy::wrong_self_convention))] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn is_nan(self) -> bool { self.value.is_nan() } #[doc =
        " Returns `true` if this value is positive infinity or negative infinity and"]
        #[doc = " `false` otherwise."] #[cfg_attr(clippy,
        allow(clippy::wrong_self_convention))] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn is_infinite(self) -> bool { self.value.is_infinite() }
        #[doc = " Returns `true` if this number is neither infinite nor `NAN`."]
        #[cfg_attr(clippy, allow(clippy::wrong_self_convention))] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn is_finite(self) -> bool { self.value.is_finite() } #[doc
        =
        " Returns `true` if the number is neither zero, infinite, subnormal, or `NAN`."]
        #[cfg_attr(clippy, allow(clippy::wrong_self_convention))] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn is_normal(self) -> bool { self.value.is_normal() } std!
        { #[doc = " Takes the cubic root of a number."] #[doc = ""] #[doc =
        doc_example!()] #[doc = " # use uom::si::f32::*;"] #[doc =
        " # use uom::si::volume::cubic_meter;"] #[doc =
        " let l: Length = Volume::new::<cubic_meter>(8.0).cbrt();"] #[doc = " ```"] #[doc
        = ""] #[doc = " The input type must have dimensions divisible by three:"] #[doc =
        ""] #[doc = doc_example!("compile_fail")] #[doc = " # use uom::si::f32::*;"]
        #[doc = " # use uom::si::area::square_meter;"] #[doc =
        " // error[E0271]: type mismatch resolving ..."] #[doc =
        " let r = Area::new::<square_meter>(8.0).cbrt();"] #[doc = " ```"] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn cbrt(self) -> Quantity < $quantities
        <$($crate::typenum::PartialQuot < D::$symbol, $crate::typenum::P3 >),+>, U, V >
        where $(D::$symbol : $crate::lib::ops::PartialDiv <$crate::typenum::P3 >, <
        D::$symbol as $crate::lib::ops::PartialDiv <$crate::typenum::P3 >>::Output :
        $crate::typenum::Integer,)+ D::Kind : $crate::marker::Div, { Quantity { dimension
        : $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData,
        value : self.value.cbrt(), } } #[doc =
        " Fused multiply-add. Computes `(self * a) + b` with only one rounding error."]
        #[doc =
        " This produces a more accurate result with better performance than a separate"]
        #[doc = " multiplication operation followed by an add."] #[doc = ""] #[doc =
        " ## Generic Parameters"] #[doc = " * `Da`: Dimension for parameter `a`."] #[doc
        = " * `Ua`: Base units for parameter `a`."] #[doc =
        " * `Ub`: Base units for parameter `b`."] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn mul_add < Da, Ua, Ub > (self, a : Quantity < Da, Ua, V
        >, b : Quantity <$quantities <$($crate::typenum::Sum < D::$symbol, Da::$symbol
        >),+>, Ub, V >,) -> Quantity <$quantities <$($crate::typenum::Sum < D::$symbol,
        Da::$symbol >),+>, U, V > where $(D::$symbol : $crate::lib::ops::Add <
        Da::$symbol >, < D::$symbol as $crate::lib::ops::Add < Da::$symbol >>::Output :
        $crate::typenum::Integer,)+ D::Kind : $crate::marker::Mul, Da : Dimension + ?
        Sized, Da::Kind : $crate::marker::Mul, Ua : Units < V > + ? Sized, Ub : Units < V
        > + ? Sized, { #[allow(unused_imports)] use $crate::num_traits::MulAdd; Quantity
        { dimension : $crate::lib::marker::PhantomData, units :
        $crate::lib::marker::PhantomData, value : self.value.mul_add(a.value, b.value), }
        } #[doc = " Raises a quantity to an integer power."] #[doc = ""] #[doc =
        doc_example!()] #[doc = " # use uom::si::f32::*;"] #[doc =
        " # use uom::si::length::meter;"] #[doc = " use uom::typenum::P2;"] #[doc = ""]
        #[doc = " let a: Area = Length::new::<meter>(3.0).powi(P2::new());"] #[doc =
        " ```"] #[doc = ""] #[doc = " ## Generic Parameters"] #[doc =
        " * `E`: `typenum::Integer` power."] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn powi < E > (self, _e : E) -> Quantity <$quantities
        <$($crate::typenum::Prod < D::$symbol, E >),+>, U, V > where $(D::$symbol :
        $crate::lib::ops::Mul < E >, < D::$symbol as $crate::lib::ops::Mul < E >>::Output
        : $crate::typenum::Integer,)+ D::Kind : $crate::marker::Mul, E :
        $crate::typenum::Integer, { Quantity { dimension :
        $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData, value
        : self.value.powi(E::to_i32()), } } #[doc =
        " Takes the square root of a number. Returns `NAN` if `self` is a negative"]
        #[doc = " number."] #[doc = ""] #[doc = doc_example!()] #[doc =
        " # use uom::si::f32::*;"] #[doc = " # use uom::si::area::square_meter;"] #[doc =
        " let l: Length = Area::new::<square_meter>(4.0).sqrt();"] #[doc = " ```"] #[doc
        = ""] #[doc = " The input type must have dimensions divisible by two:"] #[doc =
        ""] #[doc = doc_example!("compile_fail")] #[doc = " # use uom::si::f32::*;"]
        #[doc = " # use uom::si::length::meter;"] #[doc =
        " // error[E0271]: type mismatch resolving ..."] #[doc =
        " let r = Length::new::<meter>(4.0).sqrt();"] #[doc = " ```"] #[must_use =
        "method returns a new number and does not mutate the original value"]
        #[inline(always)] pub fn sqrt(self) -> Quantity < $quantities
        <$($crate::typenum::PartialQuot < D::$symbol, $crate::typenum::P2 >),+>, U, V >
        where $(D::$symbol : $crate::typenum::PartialDiv <$crate::typenum::P2 >, <
        D::$symbol as $crate::typenum::PartialDiv <$crate::typenum::P2 >>::Output :
        $crate::typenum::Integer,)+ D::Kind : $crate::marker::Div, { Quantity { dimension
        : $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData,
        value : self.value.sqrt(), } } } } } } impl < D, U, V > $crate::lib::clone::Clone
        for Quantity < D, U, V > where D : Dimension + ? Sized, U : Units < V > + ?
        Sized, V : $crate::num::Num + $crate::Conversion < V > +
        $crate::lib::clone::Clone, { #[inline(always)] fn clone(& self) -> Self { match *
        self { Quantity { ref value, .. } => { Quantity { dimension :
        $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData, value
        : $crate::lib::clone::Clone::clone(& (* value)), } } } } } impl < D, U, V >
        $crate::lib::marker::Copy for Quantity < D, U, V > where D : Dimension + ? Sized,
        U : Units < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V > +
        $crate::lib::marker::Copy, {} #[allow(non_camel_case_types)] impl < D, U, V >
        $crate::lib::fmt::Debug for Quantity < D, U, V > where D : Dimension + ? Sized, U
        : Units < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V > +
        $crate::lib::fmt::Debug, { fn fmt(& self, f : & mut $crate::lib::fmt::Formatter)
        -> $crate::lib::fmt::Result { self.value.fmt(f) $(.and_then(| _ | { let d = <
        D::$symbol as $crate::typenum::Integer >::to_i32(); if 0 != d { write!(f,
        " {}^{}", U::$name ::abbreviation(), d) } else { Ok(()) } }))+ } } impl < D, U, V
        > $crate::lib::default::Default for Quantity < D, U, V > where D : Dimension + ?
        Sized, U : Units < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V >
        + $crate::lib::default::Default, { fn default() -> Self { Quantity { dimension :
        $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData, value
        : V::default(), } } } impl < D, U, V > $crate::lib::cmp::Eq for Quantity < D, U,
        V > where D : Dimension + ? Sized, U : Units < V > + ? Sized, V :
        $crate::num::Num + $crate::Conversion < V > + $crate::lib::cmp::Eq, {} impl < D,
        U, V > $crate::lib::hash::Hash for Quantity < D, U, V > where D : Dimension + ?
        Sized, U : Units < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V >
        + $crate::lib::hash::Hash, { fn hash < H : $crate::lib::hash::Hasher > (& self,
        state : & mut H) { self.value.hash(state); } } impl < D, U, V >
        $crate::lib::ops::Neg for Quantity < D, U, V > where D : Dimension + ? Sized,
        D::Kind : $crate::marker::Neg, U : Units < V > + ? Sized, V : $crate::num::Signed
        + $crate::Conversion < V >, { type Output = Quantity < D, U, V >;
        #[inline(always)] fn neg(self) -> Self::Output { Quantity { dimension :
        $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData, value
        : - self.value, } } } impl < D, U, V > $crate::lib::cmp::Ord for Quantity < D, U,
        V > where D : Dimension + ? Sized, U : Units < V > + ? Sized, V :
        $crate::num::Num + $crate::Conversion < V > + $crate::lib::cmp::Ord, {
        #[inline(always)] fn cmp(& self, other : & Self) -> $crate::lib::cmp::Ordering {
        self.value.cmp(& other.value) } #[inline(always)] fn max(self, other : Self) ->
        Self { Quantity { dimension : $crate::lib::marker::PhantomData, units :
        $crate::lib::marker::PhantomData, value : self.value.max(other.value), } }
        #[inline(always)] fn min(self, other : Self) -> Self { Quantity { dimension :
        $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData, value
        : self.value.min(other.value), } } } autoconvert! { impl < D, Ul, Ur, V >
        $crate::lib::cmp::PartialEq < Quantity < D, Ur, V >> for Quantity < D, Ul, V >
        where D : Dimension + ? Sized, Ul : Units < V > + ? Sized, Ur : Units < V > + ?
        Sized, V : $crate::num::Num + $crate::Conversion < V >, { #[inline(always)] fn
        eq(& self, other : & Quantity < D, Ur, V >) -> bool { self.value ==
        change_base::< D, Ul, Ur, V > (& other.value) } } } not_autoconvert! { impl < D,
        U, V > $crate::lib::cmp::PartialEq for Quantity < D, U, V > where D : Dimension +
        ? Sized, U : Units < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V
        >, { #[inline(always)] fn eq(& self, other : & Self) -> bool { self.value ==
        other.value } } } autoconvert! { impl < D, Ul, Ur, V >
        $crate::lib::cmp::PartialOrd < Quantity < D, Ur, V >> for Quantity < D, Ul, V >
        where D : Dimension + ? Sized, Ul : Units < V > + ? Sized, Ur : Units < V > + ?
        Sized, V : $crate::num::Num + $crate::Conversion < V > +
        $crate::lib::cmp::PartialOrd, { #[inline(always)] fn partial_cmp(& self, other :
        & Quantity < D, Ur, V >) -> Option <$crate::lib::cmp::Ordering > { self.value
        .partial_cmp(& change_base::< D, Ul, Ur, V > (& other.value)) } #[inline(always)]
        fn lt(& self, other : & Quantity < D, Ur, V >) -> bool { self.value.lt(&
        change_base::< D, Ul, Ur, V > (& other.value)) } #[inline(always)] fn le(& self,
        other : & Quantity < D, Ur, V >) -> bool { self.value.le(& change_base::< D, Ul,
        Ur, V > (& other.value)) } #[inline(always)] fn gt(& self, other : & Quantity <
        D, Ur, V >) -> bool { self.value.gt(& change_base::< D, Ul, Ur, V > (& other
        .value)) } #[inline(always)] fn ge(& self, other : & Quantity < D, Ur, V >) ->
        bool { self.value.ge(& change_base::< D, Ul, Ur, V > (& other.value)) } } }
        not_autoconvert! { impl < D, U, V > $crate::lib::cmp::PartialOrd for Quantity <
        D, U, V > where D : Dimension + ? Sized, U : Units < V > + ? Sized, V :
        $crate::num::Num + $crate::Conversion < V > + $crate::lib::cmp::PartialOrd, {
        #[inline(always)] fn partial_cmp(& self, other : & Self) -> Option
        <$crate::lib::cmp::Ordering > { self.value.partial_cmp(& other.value) }
        #[inline(always)] fn lt(& self, other : & Self) -> bool { self.value.lt(& other
        .value) } #[inline(always)] fn le(& self, other : & Self) -> bool { self.value
        .le(& other.value) } #[inline(always)] fn gt(& self, other : & Self) -> bool {
        self.value.gt(& other.value) } #[inline(always)] fn ge(& self, other : & Self) ->
        bool { self.value.ge(& other.value) } } } autoconvert! { impl < D, Ul, Ur, V >
        $crate::lib::ops::Rem < Quantity < D, Ur, V >> for Quantity < D, Ul, V > where D
        : Dimension + ? Sized, D::Kind : $crate::marker::Rem, Ul : Units < V > + ? Sized,
        Ur : Units < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V >, {
        type Output = Quantity < D, Ul, V >; #[inline(always)] fn rem(self, rhs :
        Quantity < D, Ur, V >) -> Self::Output { Quantity { dimension :
        $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData, value
        : self.value % change_base::< D, Ul, Ur, V > (& rhs.value) } } } }
        not_autoconvert! { impl < D, U, V > $crate::lib::ops::Rem for Quantity < D, U, V
        > where D : Dimension + ? Sized, D::Kind : $crate::marker::Rem, U : Units < V > +
        ? Sized, V : $crate::num::Num + $crate::Conversion < V >, { type Output = Self;
        #[inline(always)] fn rem(self, rhs : Self) -> Self::Output { Quantity { dimension
        : $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData,
        value : self.value % rhs.value } } } } autoconvert! { impl < D, Ul, Ur, V >
        $crate::lib::ops::RemAssign < Quantity < D, Ur, V >> for Quantity < D, Ul, V >
        where D : Dimension + ? Sized, D::Kind : $crate::marker::RemAssign, Ul : Units <
        V > + ? Sized, Ur : Units < V > + ? Sized, V : $crate::num::Num +
        $crate::Conversion < V > + $crate::lib::ops::RemAssign, { #[inline(always)] fn
        rem_assign(& mut self, rhs : Quantity < D, Ur, V >) { self.value %=
        change_base::< D, Ul, Ur, V > (& rhs.value) } } } not_autoconvert! { impl < D, U,
        V > $crate::lib::ops::RemAssign for Quantity < D, U, V > where D : Dimension + ?
        Sized, D::Kind : $crate::marker::RemAssign, U : Units < V > + ? Sized, V :
        $crate::num::Num + $crate::Conversion < V > + $crate::lib::ops::RemAssign, {
        #[inline(always)] fn rem_assign(& mut self, rhs : Self) { self.value %= rhs.value
        } } } impl < D, U, V > $crate::num::Saturating for Quantity < D, U, V > where D :
        Dimension + ? Sized, D::Kind : $crate::marker::Saturating, U : Units < V > + ?
        Sized, V : $crate::num::Num + $crate::Conversion < V > + $crate::num::Saturating,
        { fn saturating_add(self, v : Self) -> Self { Quantity { value : self.value
        .saturating_add(v.value), ..self } } fn saturating_sub(self, v : Self) -> Self {
        Quantity { value : self.value.saturating_sub(v.value), ..self } } } impl < D, U,
        V > $crate::lib::iter::Sum for Quantity < D, U, V > where D : Dimension + ?
        Sized, D::Kind : $crate::marker::Add, U : Units < V > + ? Sized, V :
        $crate::num::Num + $crate::Conversion < V > + $crate::lib::iter::Sum, { fn sum <
        I > (iter : I) -> Self where I : Iterator < Item = Self >, { Quantity { dimension
        : $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData,
        value : iter.map(| v | { v.value }).sum(), } } } test! { impl < D, U, V >
        $crate::tests::Test for Quantity < D, U, V > where D : Dimension + ? Sized, U :
        Units < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V > +
        $crate::tests::Test, { fn assert_eq(lhs : & Self, rhs : & Self) {
        $crate::tests::Test::assert_eq(& lhs.value, & rhs.value); } fn
        assert_approx_eq(lhs : & Self, rhs : & Self) {
        $crate::tests::Test::assert_approx_eq(& lhs.value, & rhs.value); } fn eq(lhs : &
        Self, rhs : & Self) -> bool { $crate::tests::Test::eq(& lhs.value, & rhs.value) }
        fn approx_eq(lhs : & Self, rhs : & Self) -> bool {
        $crate::tests::Test::approx_eq(& lhs.value, & rhs.value) } } } impl < D, U, V >
        $crate::num::Zero for Quantity < D, U, V > where D : Dimension + ? Sized, D::Kind
        : $crate::marker::Add, U : Units < V > + ? Sized, V : $crate::num::Num +
        $crate::Conversion < V >, { fn zero() -> Self { Quantity { dimension :
        $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData, value
        : V::zero(), } } fn is_zero(& self) -> bool { self.value.is_zero() } } impl < D,
        U, V > $crate::ConstZero for Quantity < D, U, V > where D : Dimension + ? Sized,
        U : Units < V > + ? Sized, V : $crate::num::Num + $crate::Conversion < V > +
        $crate::ConstZero, { const ZERO : Self = Self { dimension :
        $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData, value
        : V::ZERO, }; } serde! { impl < D, U, V > $crate::serde::Serialize for Quantity <
        D, U, V > where D : Dimension + ? Sized, U : Units < V > + ? Sized, V :
        $crate::num::Num + $crate::Conversion < V > + $crate::serde::Serialize, { fn
        serialize < S > (& self, serializer : S) -> Result < S::Ok, S::Error > where S :
        $crate::serde::Serializer { self.value.serialize(serializer) } } impl <'de, D, U,
        V > $crate::serde::Deserialize <'de > for Quantity < D, U, V > where D :
        Dimension + ? Sized, U : Units < V > + ? Sized, V : $crate::num::Num +
        $crate::Conversion < V > + $crate::serde::Deserialize <'de >, { fn deserialize <
        De > (deserializer : De) -> Result < Self, De::Error > where De :
        $crate::serde::Deserializer <'de >, { let value : V =
        $crate::serde::Deserialize::deserialize(deserializer) ?; Ok(Quantity { dimension
        : $crate::lib::marker::PhantomData, units : $crate::lib::marker::PhantomData,
        value, }) } } } #[doc = " Utilities for formatting and printing quantities."] pub
        mod fmt { use $crate::lib::fmt; use super:: { Dimension, Quantity, Unit, Units,
        from_base }; use $crate::num::Num; use $crate::Conversion; use
        $crate::fmt::DisplayStyle; #[doc =
        " A struct to specify a display style and unit."] #[doc = ""] #[doc = " # Usage"]
        #[doc = " ## Indirect style"] #[doc = doc_example!()] #[doc =
        " # use uom::si::f32::*;"] #[doc =
        " # use uom::si::length::{centimeter, meter};"] #[doc =
        " # use uom::si::fmt::Arguments;"] #[doc = " # use uom::fmt::DisplayStyle::*;"]
        #[doc = " let l = Length::new::<meter>(1.0);"] #[doc =
        " let a = Length::format_args(centimeter, Description);"] #[doc = ""] #[doc =
        " assert_eq!(\"100 centimeters\", format!(\"{}\", a.with(l)));"] #[doc = " ```"]
        #[doc = ""] #[doc = " ## Direct style"] #[doc = doc_example!()] #[doc =
        " # use uom::si::f32::*;"] #[doc =
        " # use uom::si::length::{centimeter, meter};"] #[doc =
        " # use uom::si::fmt::Arguments;"] #[doc = " # use uom::fmt::DisplayStyle::*;"]
        #[doc = " let l = Length::new::<meter>(1.0);"] #[doc =
        " let a = l.into_format_args(centimeter, Description);"] #[doc = ""] #[doc =
        " assert_eq!(\"100 centimeters\", format!(\"{}\", a));"] #[doc = " ```"] #[doc =
        ""] #[doc = " ## Generic Parameters"] #[doc = " * `D`: Dimension."] #[doc =
        " * `N`: Unit."] #[allow(missing_debug_implementations)] pub struct Arguments <
        D, N > where D : Dimension + ? Sized, N : Unit + ? Sized, { pub (super) dimension
        : $crate::lib::marker::PhantomData < D >, pub (super) unit :
        $crate::lib::marker::PhantomData < N >, pub (super) style : DisplayStyle, } #[doc
        = " A struct to specify a display style and unit for a given quantity."] #[doc =
        ""] #[doc = doc_example!()] #[doc = " # use uom::si::f32::*;"] #[doc =
        " # use uom::si::length::{centimeter, meter};"] #[doc =
        " # use uom::si::fmt::Arguments;"] #[doc = " # use uom::fmt::DisplayStyle::*;"]
        #[doc = " let l = Length::new::<meter>(1.0);"] #[doc =
        " let a = l.into_format_args(centimeter, Description);"] #[doc = ""] #[doc =
        " assert_eq!(\"100 centimeters\", format!(\"{}\", a));"] #[doc = " ```"] #[doc =
        ""] #[doc = " ## Generic Parameters"] #[doc = " * `D`: Dimension."] #[doc =
        " * `U`: Base units."] #[doc = " * `V`: Value underlying storage type."] #[doc =
        " * `N`: Unit."] pub struct QuantityArguments < D, U, V, N > where D : Dimension
        + ? Sized, U : Units < V > + ? Sized, V : Num + Conversion < V >, N : Unit, { pub
        (super) arguments : Arguments < D, N >, pub (super) quantity : Quantity < D, U, V
        >, } impl < D, N > $crate::lib::clone::Clone for Arguments < D, N > where D :
        Dimension + ? Sized, N : Unit, { fn clone(& self) -> Self { * self } } impl < D,
        N > $crate::lib::marker::Copy for Arguments < D, N > where D : Dimension + ?
        Sized, N : Unit, {} impl < D, U, V, N > $crate::lib::clone::Clone for
        QuantityArguments < D, U, V, N > where D : Dimension + ? Sized, U : Units < V > +
        ? Sized, V : $crate::num::Num + $crate::Conversion < V > +
        $crate::lib::clone::Clone, N : Unit, { fn clone(& self) -> Self { Self {
        arguments : self.arguments.clone(), quantity : self.quantity.clone(), } } } impl
        < D, U, V, N > $crate::lib::marker::Copy for QuantityArguments < D, U, V, N >
        where D : Dimension + ? Sized, U : Units < V > + ? Sized, V : $crate::num::Num +
        $crate::Conversion < V > + $crate::lib::marker::Copy, N : Unit, {} macro_rules!
        format_arguments { ($style : ident) => { impl < D, U, V, N > fmt::$style for
        QuantityArguments < D, U, V, N > where D : Dimension + ? Sized, U : Units < V > +
        ? Sized, V : Num + Conversion < V > + fmt::$style, N : Unit + Conversion < V, T =
        V::T >, { fn fmt(& self, f : & mut fmt::Formatter) -> fmt::Result { let value =
        from_base::< D, U, V, N > (& self.quantity.value); value.fmt(f) ?; write!(f,
        " {}", match self.arguments.style { DisplayStyle::Abbreviation =>
        N::abbreviation(), DisplayStyle::Description => { if value.is_one() {
        N::singular() } else { N::plural() } }, }) } } }; } format_arguments!(Binary);
        format_arguments!(Debug); format_arguments!(Display);
        format_arguments!(LowerExp); format_arguments!(LowerHex);
        format_arguments!(Octal); format_arguments!(UpperExp);
        format_arguments!(UpperHex); } #[doc =
        " Macro to implement [`Quantity`] type aliases for a specific"] #[doc =
        " [system of units][units] and value storage type."] #[doc = ""] #[doc =
        " * `$system`: Path to the module where the [`system!`] macro was run"] #[doc =
        "   (e.g. `uom::si`)."] #[doc =
        " * `$V`: Underlying value storage type (e.g. `f32`)."] #[doc =
        " * `$U`: Optional. Base units. Pass as a tuple with the desired units: (e.g. `(meter,"]
        #[doc =
        "   kilogram, second, ampere, kelvin, mole, candela)`). The system's base units will be"]
        #[doc =
        "   used if no value is provided. When a value is provided a new trait type alias,"]
        #[doc =
        "   `Units`, is defined. Note that a unit with a non-zero constant factor is not"]
        #[doc = "   currently supported as a base unit."] #[doc = ""] #[doc =
        " An example invocation is given below for a meter-kilogram-second system setup in the"]
        #[doc =
        " module `mks` with a system of quantities name `Q`. The `#[macro_use]` attribute must be"]
        #[doc =
        " used when including the `uom` crate to make macros for predefined systems available."]
        #[doc =
        " The optional units parameter to change the base units is included commented out."]
        #[doc = ""] #[doc = " ```"] #[doc = " #[macro_use]"] #[doc =
        " extern crate uom;"] #[doc = ""] #[doc = " # fn main() { }"] #[doc =
        " # mod mks {"] #[doc = " #     #[macro_use]"] #[doc = " #     mod length {"]
        #[doc = " #         quantity! {"] #[doc =
        " #             /// Length (base unit meter, m)."] #[doc =
        " #             quantity: Length; \"length\";"] #[doc =
        " #             /// Length dimension, m."] #[doc =
        " #             dimension: Q<P1 /*length*/, Z0 /*mass*/, Z0 /*time*/>;"] #[doc =
        " #             units {"] #[doc =
        " #                 @meter: 1.0E0; \"m\", \"meter\", \"meters\";"] #[doc =
        " #                 @foot: 3.048E-1; \"ft\", \"foot\", \"feet\";"] #[doc =
        " #             }"] #[doc = " #         }"] #[doc = " #     }"] #[doc =
        " #     #[macro_use]"] #[doc = " #     mod mass {"] #[doc =
        " #         quantity! {"] #[doc =
        " #             /// Mass (base unit kilogram, kg)."] #[doc =
        " #             quantity: Mass; \"mass\";"] #[doc =
        " #             /// Mass dimension, kg."] #[doc =
        " #             dimension: Q<Z0 /*length*/, P1 /*mass*/, Z0 /*time*/>;"] #[doc =
        " #             units {"] #[doc =
        " #                 @kilogram: 1.0; \"kg\", \"kilogram\", \"kilograms\";"] #[doc
        = " #             }"] #[doc = " #         }"] #[doc = " #     }"] #[doc =
        " #     #[macro_use]"] #[doc = " #     mod time {"] #[doc =
        " #         quantity! {"] #[doc =
        " #             /// Time (base unit second, s)."] #[doc =
        " #             quantity: Time; \"time\";"] #[doc =
        " #             /// Time dimension, s."] #[doc =
        " #             dimension: Q<Z0 /*length*/, Z0 /*mass*/, P1 /*time*/>;"] #[doc =
        " #             units {"] #[doc =
        " #                 @second: 1.0; \"s\", \"second\", \"seconds\";"] #[doc =
        " #             }"] #[doc = " #         }"] #[doc = " #     }"] #[doc =
        " #     system! {"] #[doc = " #         /// System of quantities, Q."] #[doc =
        " #         quantities: Q {"] #[doc = " #             length: meter, L;"] #[doc =
        " #             mass: kilogram, M;"] #[doc = " #             time: second, T;"]
        #[doc = " #         }"] #[doc = " #         /// System of units, U."] #[doc =
        " #         units: U {"] #[doc = " #             mod length::Length,"] #[doc =
        " #             mod mass::Mass,"] #[doc = " #             mod time::Time,"] #[doc
        = " #         }"] #[doc = " #     }"] #[doc = " mod f32 {"] #[doc =
        "     Q!(crate::mks, f32/*, (centimeter, gram, second)*/);"] #[doc = " }"] #[doc
        = " # }"] #[doc = " ```"] #[doc = ""] #[doc =
        " [units]: https://jcgm.bipm.org/vim/en/1.13.html"] #[macro_export] macro_rules!
        $quantities { ($path : path) => { use $path as __system; $(#[doc =
        " [`Quantity`](crate::si::Quantity) type alias using the default base units"]
        #[doc = " parameterized on the underlying storage type."] #[doc = ""] #[doc =
        " ## Generic Parameters"] #[doc = " * `V`: Underlying storage type."]
        #[allow(dead_code)] #[allow(unused_qualifications)] pub type $quantity < V > =
        __system::$module ::$quantity < __system::$units < V >, V >;)+ }; ($path : path,
        $V : ty) => { use $path as __system; $(#[doc =
        " [`Quantity`](crate::si::Quantity) type alias using the default base units."]
        #[allow(dead_code)] #[allow(unused_qualifications)] pub type $quantity =
        __system::$module ::$quantity < __system::$units <$V >, $V >;)+ }; ($path : path,
        $V : ty, $U : tt) => { system_quantities!($path, $V; $($name),+; $U; $($module
        ::$quantity),+); }; }
    };
}
#[macro_export]
#[doc(hidden)]
macro_rules! system_quantities {
    (
        $path:path, $V:ty; $($name:ident),+; ($($U:ident),+); $($module:ident
        ::$quantity:ident),+
    ) => {
        use $path as __system; #[doc =
        " `Units` trait type alias to identify a [system of units][units] based on the set of"]
        #[doc = " given [base units][base] of a [system of quantities][quantities]."]
        #[doc = ""] #[doc = " [units]: https://jcgm.bipm.org/vim/en/1.13.html"] #[doc =
        " [base]: https://jcgm.bipm.org/vim/en/1.10.html"] #[doc =
        " [quantities]: https://jcgm.bipm.org/vim/en/1.3.html"] pub type Units = dyn
        __system::Units <$V, $($name = __system::$name ::$U,)+>; $(#[doc =
        " [`Quantity`](crate::si::Quantity) type alias using the given base units."]
        #[allow(dead_code)] #[allow(unused_qualifications)] pub type $quantity =
        __system::$module ::$quantity < Units, $V >;)+
    };
}
