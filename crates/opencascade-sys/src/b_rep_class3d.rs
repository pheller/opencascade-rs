pub use inner::*;

#[cxx::bridge]
mod inner {
    unsafe extern "C++" {
        include!("opencascade-sys/include/b_rep_class3d.hxx");

        type TopoDS_Shape = crate::topo_ds::TopoDS_Shape;
        type gp_Pnt = crate::gp::gp_Pnt;
        type TopAbs_State = crate::top_abs::TopAbs_State;

        type BRepClass3d_SolidClassifier;
        #[cxx_name = "construct_unique"]
        pub fn BRepClass3d_SolidClassifier_new(
            shape: &TopoDS_Shape,
        ) -> UniquePtr<BRepClass3d_SolidClassifier>;
        pub fn Perform(
            self: Pin<&mut BRepClass3d_SolidClassifier>,
            point: &gp_Pnt,
            tolerance: f64,
        );
        pub fn State(self: &BRepClass3d_SolidClassifier) -> TopAbs_State;
    }
}
