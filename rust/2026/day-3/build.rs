fn main() {
	println!("cargo::rerun-if-changed=.");
	println!("cargo::rerun-if-changed=../../../data");
}
