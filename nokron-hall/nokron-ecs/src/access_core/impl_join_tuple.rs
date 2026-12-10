use crate::{Entity, Join, JoinAccess, JoinIter, JoinTuple};

macro_rules! impl_join_tuple {
    ($first_ty:ident:$first_var:ident:$first_idx:tt,
     $($ty:ident:$var:ident:$idx:tt),+ $(,)?) => {
        unsafe impl<$first_ty: JoinAccess, $($ty: JoinAccess),+> JoinTuple
            for ($first_ty, $($ty,)+)
        {
            type Pointers = (
                $first_ty::Pointer,
                $($ty::Pointer,)+
            );

            type Item<'a> = (
                $first_ty::Item<'a>,
                $($ty::Item<'a>,)+
            ) where Self: 'a;

            fn into_pointers(self) -> Self::Pointers {
                let ($first_var, $($var,)+) = self;

                (
                    $first_var.into_pointer(),
                    $($var.into_pointer(),)+
                )
            }

            unsafe fn entities(
                pointers: &Self::Pointers,
            ) -> (*const Entity, usize) {
                unsafe {
                    $first_ty::entities(pointers.$first_idx)
                }
            }

            unsafe fn get<'a>(
                pointers: &mut Self::Pointers,
                entity: Entity,
            ) -> Option<Self::Item<'a>>
            where
                Self: 'a,
            {
                let $first_var = unsafe {
                    $first_ty::get(pointers.$first_idx, entity)
                }?;

                $(
                    let $var = unsafe {
                        $ty::get(pointers.$idx, entity)
                    }?;
                )+

                Some(($first_var, $($var,)+))
            }
        }

        impl<$first_ty: JoinAccess, $($ty: JoinAccess),+> Join
            for ($first_ty, $($ty,)+)
        {
            type Item<'a> = (
                $first_ty::Item<'a>,
                $($ty::Item<'a>,)+
            ) where Self: 'a;

            type Iter<'a> = JoinIter<'a, Self>
            where
                Self: 'a;

            #[inline]
            fn iter<'a>(self) -> Self::Iter<'a>
            where
                Self: 'a,
            {
                JoinIter::new(self)
            }
        }
    };
}

impl_join_tuple!(A:a:0, B:b:1);
impl_join_tuple!(A:a:0, B:b:1, C:c:2);
impl_join_tuple!(A:a:0, B:b:1, C:c:2, D:d:3);
impl_join_tuple!(A:a:0, B:b:1, C:c:2, D:d:3, E:e:4);
impl_join_tuple!(A:a:0, B:b:1, C:c:2, D:d:3, E:e:4, F:f:5);
impl_join_tuple!(A:a:0, B:b:1, C:c:2, D:d:3, E:e:4, F:f:5, G:g:6);
impl_join_tuple!(A:a:0, B:b:1, C:c:2, D:d:3, E:e:4, F:f:5, G:g:6, H:h:7);
impl_join_tuple!(A:a:0, B:b:1, C:c:2, D:d:3, E:e:4, F:f:5, G:g:6, H:h:7, I:i:8);
impl_join_tuple!(A:a:0, B:b:1, C:c:2, D:d:3, E:e:4, F:f:5, G:g:6, H:h:7, I:i:8, J:j:9);
impl_join_tuple!(A:a:0, B:b:1, C:c:2, D:d:3, E:e:4, F:f:5, G:g:6, H:h:7, I:i:8, J:j:9, K:k:10);
impl_join_tuple!(A:a:0, B:b:1, C:c:2, D:d:3, E:e:4, F:f:5, G:g:6, H:h:7, I:i:8, J:j:9, K:k:10, L:l:11);
impl_join_tuple!(A:a:0, B:b:1, C:c:2, D:d:3, E:e:4, F:f:5, G:g:6, H:h:7, I:i:8, J:j:9, K:k:10, L:l:11, M:m:12);
