use godot::prelude::*;

struct GdExtAsyncExtension;

#[gdextension]
unsafe impl ExtensionLibrary for GdExtAsyncExtension {}

#[derive(GodotClass)]
#[class(base=Node)]
struct TestMain {
    base: Base<Node>,
}

#[godot_api]
impl INode for TestMain {
    fn init(base: Base<Node>) -> Self {
        godot_print!("Hello world from Rust!");
        Self { base }
    }
}
