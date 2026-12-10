use crate::Entity;

pub trait Join {
    type Item<'a>
    where
        Self: 'a;

    type Iter<'a>: Iterator<Item = (Entity, Self::Item<'a>)>
    where
        Self: 'a;

    fn iter<'a>(self) -> Self::Iter<'a>
    where
        Self: 'a;
}
