use wasmi::{Engine, Linker, Module, Store, Instance};
use anyhow::{Result, anyhow};

pub struct PincerExecutor {
    engine: Engine,
}

impl PincerExecutor {
    pub fn new() -> Self {
        Self {
            engine: Engine::default(),
        }
    }

    /// Runs a WASM skill. 
    /// - wasm_bytes: The actual compiled code
    /// - input: A number passed to the code
    pub fn run_skill(&self, wasm_bytes: &[u8], input: i32) -> Result<i32> {
        let engine = Engine::default();
        let module = Module::new(&engine, wasm_bytes)?;
    
        // Create the hardware limb
        let limb = GpioLimb::new(pin);
    
        // The Store holds our hardware state
        let mut store = Store::new(&engine, limb);
        let mut linker = <Linker<GpioLimb>>::new(&engine);

        // NEW: We define a function "crab_toggle" that the WASM code can call
        linker.define_func(
                "env",
                "crab_toggle",
                |mut caller: Caller<'_, GpioLimb>, state: i32| {
                    let limb = caller.data();
                    let _ = limb.set_state(state);
                },
        )?;

        let instance = linker
            .instantiate(&mut store, &module)?
            .start(&mut store)?;

        let run_func = instance.get_typed_func::<i32, i32>(&store, "run")?;
        let result = run_func.call(&mut store, input)?;
    
        Ok(result)
    }
}
