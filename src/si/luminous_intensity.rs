//! Luminous intensity (base unit candela, cd).
quantity! {
    #[doc = " Luminous intensity (base unit candela, cd)."] quantity : LuminousIntensity;
    "luminous intensity"; #[doc =
    " Dimension of luminous intensity, J (base unit candela, cd)."] dimension : ISQ < Z0,
    Z0, Z0, Z0, Z0, Z0, P1 >; units { @ yottacandela : prefix!(yotta); "Ycd",
    "yottacandela", "yottacandelas"; @ zettacandela : prefix!(zetta); "Zcd",
    "zettacandela", "zettacandelas"; @ exacandela : prefix!(exa); "Ecd", "exacandela",
    "exacandelas"; @ petacandela : prefix!(peta); "Pcd", "petacandela", "petacandelas"; @
    teracandela : prefix!(tera); "Tcd", "teracandela", "teracandelas"; @ gigacandela :
    prefix!(giga); "Gcd", "gigacandela", "gigacandelas"; @ megacandela : prefix!(mega);
    "Mcd", "megacandela", "megacandelas"; @ kilocandela : prefix!(kilo); "kcd",
    "kilocandela", "kilocandelas"; @ hectocandela : prefix!(hecto); "hcd",
    "hectocandela", "hectocandelas"; @ decacandela : prefix!(deca); "dacd",
    "decacandela", "decacandelas"; #[doc =
    " The candela is the SI unit of luminous intensity in a given direction. It is defined by"]
    #[doc =
    " taking the fixed numerical value of the luminous efficacy of monochromatic radiation of"]
    #[doc =
    " frequency 540 × 10¹² Hz, *K*<sub>cd</sub>, to be 683 when expressed in the unit lm W⁻¹,"]
    #[doc =
    " which is equal to cd sr W⁻¹, or cd sr kg⁻¹ m⁻² s³, where the kilogram, meter, and second"]
    #[doc = " are defined in terms of *h*, *c* and ∆*ν*<sub>Cs</sub>."] @ candela :
    prefix!(none); "cd", "candela", "candelas"; @ decicandela : prefix!(deci); "dcd",
    "decicandela", "decicandelas"; @ centicandela : prefix!(centi); "ccd",
    "centicandela", "centicandelas"; @ millicandela : prefix!(milli); "mcd",
    "millicandela", "millicandelas"; @ microcandela : prefix!(micro); "µcd",
    "microcandela", "microcandelas"; @ nanocandela : prefix!(nano); "ncd", "nanocandela",
    "nanocandelas"; @ picocandela : prefix!(pico); "pcd", "picocandela", "picocandelas";
    @ femtocandela : prefix!(femto); "fcd", "femtocandela", "femtocandelas"; @
    attocandela : prefix!(atto); "acd", "attocandela", "attocandelas"; @ zeptocandela :
    prefix!(zepto); "zcd", "zeptocandela", "zeptocandelas"; @ yoctocandela :
    prefix!(yocto); "ycd", "yoctocandela", "yoctocandelas"; }
}
