fn main() {
    // On web, set a nicer panic message in the browser console.
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();

    beby_template::run();
}
