#![allow(non_snake_case)]

use crate::{Scene, SystemParam, SystemParamError, UnsafeScene};

macro_rules! impl_system_param {
    ($($param:ident),+ $(,)?) => {
        impl<$($param),+> SystemParam for ($($param,)+)
        where
            $($param: SystemParam,)+
        {
            type Item<'w> = (
                $(<$param as SystemParam>::Item<'w>,)+
            );

            fn init(scene: &mut Scene) {
                $(
                    <$param as SystemParam>::init(scene);
                )+
            }

             #[track_caller]
            fn fetch<'w>(scene: UnsafeScene<'w>) -> Result<Self::Item<'w>, SystemParamError> {
                Ok((
                    $(<$param as SystemParam>::fetch(scene)?,)+
                ))
            }
        }
    };
}

impl_system_param!(P1);
impl_system_param!(P1, P2);
impl_system_param!(P1, P2, P3);
impl_system_param!(P1, P2, P3, P4);
impl_system_param!(P1, P2, P3, P4, P5);
impl_system_param!(P1, P2, P3, P4, P5, P6);
impl_system_param!(P1, P2, P3, P4, P5, P6, P7);
impl_system_param!(P1, P2, P3, P4, P5, P6, P7, P8);
impl_system_param!(P1, P2, P3, P4, P5, P6, P7, P8, P9);
impl_system_param!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10);
impl_system_param!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11);
impl_system_param!(P1, P2, P3, P4, P5, P6, P7, P8, P9, P10, P11, P12);
