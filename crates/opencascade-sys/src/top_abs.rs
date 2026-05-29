pub use inner::*;

#[cxx::bridge]
mod inner {
    #[repr(u32)]
    #[derive(Debug)]
    pub enum TopAbs_ShapeEnum {
        TopAbs_COMPOUND,
        TopAbs_COMPSOLID,
        TopAbs_SOLID,
        TopAbs_SHELL,
        TopAbs_FACE,
        TopAbs_WIRE,
        TopAbs_EDGE,
        TopAbs_VERTEX,
        TopAbs_SHAPE,
    }

    #[repr(u32)]
    #[derive(Debug)]
    pub enum TopAbs_Orientation {
        TopAbs_FORWARD,
        TopAbs_REVERSED,
        TopAbs_INTERNAL,
        TopAbs_EXTERNAL,
    }

    #[repr(u32)]
    #[derive(Debug)]
    pub enum TopAbs_State {
        TopAbs_IN,
        TopAbs_OUT,
        TopAbs_ON,
        TopAbs_UNKNOWN,
    }

    unsafe extern "C++" {
        include!("opencascade-sys/include/top_abs.hxx");

        type TopAbs_Orientation;
        type TopAbs_ShapeEnum;
        type TopAbs_State;
    }
}
