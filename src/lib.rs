// Shared by the standalone tests and the native bundle.
mod machine;
mod processing;
mod tour;

use mod_api::*;
use std::sync::Mutex;

struct Rocket {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    age: u32,
}

#[derive(Default)]
struct Sample {
    recipes: std::sync::Arc<processing::ProcessingRecipes>,
    machine: std::sync::OnceLock<BlockKey>,
    rockets: Mutex<Vec<Rocket>>,
}

#[mod_api::horizon_mod]
impl Hooks for Sample {
    fn server_tick_rate_changed(
        &self,
        host: &mut dyn ServerHost,
        _: &mut ServerTickRateChangedEvent,
    ) {
        let _ = host
            .messages()
            .broadcast(Text::literal("Machine Sample: tick-rate update observed."));
    }

    fn server_about_to_start(&self, _: &mut dyn ServerHost, _: &mut ServerAboutToStartEvent) {
        self.recipes.clear();
        if let Ok(mut list) = self.rockets.lock() {
            list.clear();
        }
    }

    fn datapack_sync(&self, host: &mut dyn ServerHost, _: &mut DatapackSyncEvent<'_>) {
        self.recipes.publish(host);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        self.recipes.clear();
    }

    fn entity_interact(
        &self,
        host: HostSide<'_>,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => tour::attachments::inspect(host, event),
            HostSide::Client(_) => None,
        }
    }

    fn add_server_reload_listeners(
        &self,
        _: &dyn Host,
        event: &mut AddServerReloadListenersEvent<'_>,
    ) {
        tour::reload::server(event);
    }

    fn add_client_reload_listeners(
        &self,
        _: &dyn ClientHost,
        event: &mut AddClientReloadListenersEvent<'_>,
    ) {
        tour::reload::client(event);
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        tour::client::input(host, event);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        tour::services::register(event);
        tour::fluids::register(event);
        event
            .commands
            .push(Command::op("machine_sample rpg <yaw:float> <pitch:float>", 0));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals == ["machine_sample", "rpg"] {
            let [x, y, z] = event.command.position;
            let yaw = match event.command.argument("yaw") {
                Some(CommandArgumentValue::Float(v)) => (*v as f64).to_radians(),
                _ => 0.0,
            };
            let pitch = match event.command.argument("pitch") {
                Some(CommandArgumentValue::Float(v)) => (*v as f64).to_radians(),
                _ => -0.15,
            };
            let dx = -yaw.sin() * pitch.cos();
            let dy = -pitch.sin();
            let dz = yaw.cos() * pitch.cos();
            let speed = 2.6;

            if let Ok(mut list) = self.rockets.lock() {
                list.push(Rocket {
                    x: x + dx * 1.5,
                    y: y + 1.5 + dy * 1.5,
                    z: z + dz * 1.5,
                    vx: dx * speed,
                    vy: dy * speed,
                    vz: dz * speed,
                    age: 0,
                });
            }
            let _ = host
                .commands()
                .feedback(Text::literal("RPG-7: ракета запущена!"));
            return Flow::Cancel;
        }
        if matches!(tour::services::run(host, event), Flow::Cancel) {
            return Flow::Cancel;
        }
        tour::fluids::run(host, event, self.machine.get().copied())
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent) {
        let Ok(mut list) = self.rockets.lock() else {
            return;
        };
        let mut i = 0;
        while i < list.len() {
            let r = &mut list[i];
            r.vy -= 0.04;
            r.vx *= 0.99;
            r.vz *= 0.99;
            r.x += r.vx;
            r.y += r.vy;
            r.z += r.vz;
            r.age += 1;

            if r.age > 35 || r.y  ModContainer {
    ModContainer {
        slots: 5,
        faces: std::array::from_fn(|_| vec![0, 1]),
        inputs: vec![0],
        outputs: vec![1],
        menu: Some("minecraft:hopper".into()),
    }
}

pub const RPG_ITEM: &str = "machine_sample:rpg7";
pub const MACHINE: &str = "machine_sample:machine";
pub const PROCESSING_RECIPE_TYPE: &str = "machine_sample:processing";
pub const PROCESSING_SERIALIZER: &str = "machine_sample:processing_json";
pub const PIPE: &str = "machine_sample:pipe";
pub const DURATION: i32 = 40;
pub const DEPOSIT: i32 = 0;

pub fn fill_empty<T>(slot: &mut Option<T>, extract: impl FnOnce() -> Option<T>) {
    if slot.is_none() {
        *slot = extract();
    }
}

pub fn deposit_count(carried: u32, input: u32, limit: u32, compatible: bool) -> u32 {
    if compatible {
        carried.min(limit.saturating_sub(input))
    } else {
        0
    }
}

pub fn advance(progress: i32, can_process: bool, duration: i32) -> (i32, bool) {
    if !can_process {
        return (0, false);
    }
    let next = progress.clamp(0, duration - 1) + 1;
    if next == duration {
        (0, true)
    } else {
        (next, false)
    }
}
