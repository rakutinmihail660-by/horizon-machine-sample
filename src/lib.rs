use horizon_mod_api::prelude::*;

struct Rocket {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    age: u32,
}

#[horizon_mod]
pub struct SquadRpgMod {
    rockets: Vec<Rocket>,
}

impl Mod for SquadRpgMod {
    fn on_init(&mut self, host: &mut Host) {
        self.rockets = Vec::new();
        host.register_item(ItemDef {
            id: "squad_rpg:rpg7".into(),
            max_stack_size: 1,
        });
    }

    fn on_item_use(&mut self, host: &mut Host, ctx: ItemUseContext) {
        if ctx.item_id == "squad_rpg:rpg7" {
            let speed = 2.8; // Начальная скорость ракеты (блоков за тик)
            let dir = ctx.look_direction;
            
            self.rockets.push(Rocket {
                x: ctx.player_pos.x + dir.x * 1.2,
                y: ctx.player_pos.y + 1.5 + dir.y * 1.2,
                z: ctx.player_pos.z + dir.z * 1.2,
                vx: dir.x * speed,
                vy: dir.y * speed,
                vz: dir.z * speed,
                age: 0,
            });
        }
    }

    fn on_tick(&mut self, host: &mut Host) {
        let mut i = 0;
        while i < self.rockets.len() {
            let r = &mut self.rockets[i];
            
            // Баллистика: гравитация тянет вниз, сопротивление воздуха замедляет
            r.vy -= 0.04; 
            r.vx *= 0.99;
            r.vz *= 0.99;

            r.x += r.vx;
            r.y += r.vy;
            r.z += r.vz;
            r.age += 1;

            // След от дыма и огня
            host.spawn_particle("minecraft:flame", r.x, r.y, r.z);
            host.spawn_particle("minecraft:large_smoke", r.x, r.y, r.z);

            // Проверка попадания в блок или истечения времени полёта (5 секунд)
            let hit_block = !host.is_air_block(r.x as i32, r.y as i32, r.z as i32);
            if hit_block || r.age > 100 {
                // Взрыв силой 7.0 (мощнее динамита) с разрушением блоков
                host.create_explosion(r.x, r.y, r.z, 7.0, true);
                self.rockets.remove(i);
            } else {
                i += 1;
            }
        }
    }
}
