pub struct SessionSkill {
    pub sid: &'static str,
    pub trigger_weapon_kind: i32,
}

pub static SESSION_SKILLS: &[SessionSkill] = &[
    SessionSkill {
        sid: "SwordSession",
        trigger_weapon_kind: 1
    },
    SessionSkill {
        sid: "LanceSession",
        trigger_weapon_kind: 2
    },
    SessionSkill {
        sid: "AxeSession",
        trigger_weapon_kind: 3
    },
    SessionSkill {
        sid: "BowSession",
        trigger_weapon_kind: 4
    },
    SessionSkill {
        sid: "KnifeSession",
        trigger_weapon_kind: 5
    },
    SessionSkill {
        sid: "TomeSession",
        trigger_weapon_kind: 6
    },
    SessionSkill {
        sid: "FistSession",
        trigger_weapon_kind: 8
    },
];
