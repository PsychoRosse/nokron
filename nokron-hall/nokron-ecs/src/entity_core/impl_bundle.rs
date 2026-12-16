#![allow(non_snake_case)]

use crate::{Bundle, Component, ComponentRegistry, Entity};

macro_rules! impl_bundle {
    ($($component:ident),+) => {
        impl<$($component: Component),+> Bundle for ($($component,)+) {
            fn insert(
                self,
                entity: Entity,
                components: &mut ComponentRegistry,
            ) {
                let ($($component,)+) = self;

                $(
                    components.insert(entity, $component);
                )+
            }
        }
    };
}

impl_bundle!(A);
impl_bundle!(A, B);
impl_bundle!(A, B, C);
impl_bundle!(A, B, C, D);
impl_bundle!(A, B, C, D, E);
impl_bundle!(A, B, C, D, E, F);
impl_bundle!(A, B, C, D, E, F, G);
impl_bundle!(A, B, C, D, E, F, G, H);
impl_bundle!(A, B, C, D, E, F, G, H, I);
impl_bundle!(A, B, C, D, E, F, G, H, I, J);
impl_bundle!(A, B, C, D, E, F, G, H, I, J, K);
impl_bundle!(A, B, C, D, E, F, G, H, I, J, K, L);
