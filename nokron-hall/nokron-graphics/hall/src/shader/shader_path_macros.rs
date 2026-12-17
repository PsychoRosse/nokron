#[macro_export]
macro_rules! shader_path {
    ($vertex:literal, $fragment:literal) => {
        $crate::ShaderPath::new(
            include_str!(concat!(
                "../../../../../nokron-resources/wgsl/",
                $vertex,
                ".wgsl"
            )),
            include_str!(concat!(
                "../../../../../nokron-resources/wgsl/",
                $fragment,
                ".wgsl"
            )),
        )
    };
}
