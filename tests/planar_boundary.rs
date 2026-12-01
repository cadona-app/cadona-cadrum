use cadrum::{BoundaryEdge, BoundaryVertex, Solid};

#[test]
fn rejects_empty_or_dangling_planar_boundaries() {
	assert!(Solid::from_planar_shell(&[], &[], &[]).is_err());
	let vertices = [BoundaryVertex { point: [0.; 3] }];
	let edges = [BoundaryEdge { start: 0, end: 1 }];
	assert!(Solid::from_planar_shell(&vertices, &edges, &[]).is_err());
}
