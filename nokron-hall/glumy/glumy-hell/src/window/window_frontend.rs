use math::Extent;

pub trait WindowFrontend {
    fn redraw(&self);

    fn size(&self) -> Extent;
}
