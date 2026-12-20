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

    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if let HostSide::Server(server) = host {
            if event.item.id() == RPG_ITEM {
                let pos = event.player.position();
                let look = event.player.look_angle();
                let speed = 2.6;

                if let Ok(mut list) = self.rockets.lock() {
                    list.push(Rocket {
                        x: pos.x + look.x * 1.5,
                        y: pos.y + 1.5 + look.y * 1.5,
                        z: pos.z + look.z * 1.5,
                        vx: look.x * speed,
                        vy: look.y * speed,
                        vz: look.z * speed,
                        age: 0,
                    });
                }
                let _ = server
                    .messages()
                    .broadcast(Text::literal("RPG-7: выстрел!"));
                return Some(InteractionResult::Success);
            }
        }
        None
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

            let hit = !host.world().is_air(BlockPos::new(
                r.x.floor() as i32,
                r.y.floor() as i32,
                r.z.floor() as i32,
            ));

            if hit || r.age > 100 {
                let cmd = format!(
                    "summon minecraft:tnt {:.2} {:.2} {:.2} {{fuse:0}}",
                    r.x, r.y, r.z
                );
                let _ = host.commands().run_silent(&cmd);
                list.remove(i);
            } else {
                let trail = format!(
                    "particle minecraft:flame {:.2} {:.2} {:.2} 0 0 0 0.01 2",
                    r.x, r.y, r.z
                );
                let _ = host.commands().run_silent(&trail);
                i += 1;
            }
        }
    }

    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar.register_recipe_type(PROCESSING_RECIPE_TYPE);
        registrar.register_raw_recipe_serializer(PROCESSING_SERIALIZER, PROCESSING_RECIPE_TYPE);
        let _ = registrar.item_key(RPG_ITEM);
        let machine_block = registrar.block_key(MACHINE);
        registrar.block_container(&machine_block, container());
        registrar.block_fluids(&machine_block, tour::fluids::tanks());
        registrar.block_energy(&machine_block, tour::energy::buffer());
        let _ = self.machine.set(machine_block);
        let pipe = registrar.block_key(PIPE);
        tour::client::register(registrar);
        let automatic_input = tour::policy::register(registrar);
        let machine = registrar
            .block_entity_type("machine")
            .blocks(&[MACHINE])
            .build();
        registrar
            .block_entity_part(
                &machine,
                machine::Machine {
                    pipe,
                    automatic_input,
                    recipes: self.recipes.clone(),
                },
            )
            .expect("native block entity type");
    }
}

fn container() -> ModContainer {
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
