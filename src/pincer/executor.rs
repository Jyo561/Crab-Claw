// src/pincer/executor.rs
use wasmi::{Engine, Linker, Module, Store, Caller};
use crate::hardware::GpioLimb;

pub struct PincerExecutor {
    engine: Engine,
    linker: Linker<GpioLimb>, // Move linker here
}

impl PincerExecutor {
    pub fn new() -> Self {
        let engine = Engine::default();
        let mut linker = <Linker<GpioLimb>>::new(&engine);

        // Define hardware access ONCE at startup
        linker.define_func("env", "crab_toggle", |mut caller: Caller<'_, GpioLimb>, state: i32| {
            caller.data().set_state(state);
        }).expect("Failed to define hardware host function");

        Self { engine, linker }
    }

    pub fn run_skill(&self, wasm_bytes: &[u8], input: i32) -> anyhow::Result<i32> {
        let module = Module::new(&self.engine, wasm_bytes)?;
        let mut store = Store::new(&self.engine, GpioLimb::new(4));
        
        // Use the pre-warmed linker
        let instance = self.linker.instantiate(&mut store, &module)?.start(&mut store)?;
        let run_func = instance.get_typed_func::<i32, i32>(&store, "run")?;
        
        Ok(run_func.call(&mut store, input)?)
    }
}
