#![allow(non_snake_case)]

use crate::{SystemParam, SystemParamFunction};

macro_rules! impl_system_param_function {
    ($($param:ident),+ $(,)?) => {
        impl<F, $($param),+> SystemParamFunction<fn($($param),+) -> ()> for F
        where
            $($param: SystemParam,)+
            F: FnMut($($param),+) + for<'w> FnMut($(<$param as SystemParam>::Item<'w>),+),
        {
            type Param = ($($param,)+);

            fn run(&mut self, params: <Self::Param as SystemParam>::Item<'_>) {
                let ($($param,)+) = params;
                self($($param),+);
            }
        }
    };
}

impl_system_param_function!(P1);
impl_system_param_function!(P1, P2);
impl_system_param_function!(P1, P2, P3);
impl_system_param_function!(P1, P2, P3, P4);
impl_system_param_function!(P1, P2, P3, P4, P5);
impl_system_param_function!(P1, P2, P3, P4, P5, P6);
impl_system_param_function!(P1, P2, P3, P4, P5, P6, P7);
impl_system_param_function!(P1, P2, P3, P4, P5, P6, P7, P8);
impl_system_param_function!(P1, P2, P3, P4, P5, P6, P7, P8, P9);
impl_system_param_function!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10);
impl_system_param_function!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11);
impl_system_param_function!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12);
