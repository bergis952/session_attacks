
use unity::prelude::*;
use unity::IlNull;
use engage::unity_engine::IComponentMethods;
use engage::app::battlecalculator::BattleCalculator;
use engage::app::BattleInfoSide;
use engage::system::collections::generic::List_1;
use engage::List_1Ext;
use engage::app::IUnitItem;
use engage::app::IItemDataMethods;
use engage::app::ItemData_Kinds;
use engage::app::IBattleInfoSide;
use engage::app::IBattleDetailMethods;
use engage::app::IUnit;
use engage::app::ISkillArray;
use engage::app::ISkillData;
use engage::app::BattleCalculator_OrderList;
use engage::app::IBattleCalculator;
use engage::app::IBattleCalculatorMethods;
use engage::app::IPool_List_1;
use engage::app::IPool_List_1Methods;
use engage::app::IBattleCalculator_Order;
use engage::app::SkillData;
use engage::app::IBattleInfo;
use engage::app::IBattleSide_ContainerArray_1Methods;
use engage::app::IBitField32;
use engage::app::Mess;
use engage::app::InfoUtil;
use engage::app::mapbattleinfosequenceattack::MapBattleInfoSequenceAttack;
use engage::app::IMapBattleInfoSequenceAttack;
use engage::app::SkillData_Flags;
use engage::app::ISkillDataMethods;
use engage::app::ItemData;
use engage::system::collections::generic::IList_1Methods;
use engage::system::collections::generic::IList_1;
use engage::app::IBattleSide_ContainerArray_1;
use engage::app::IUnitMethods;
use engage::combat::CombatRecord;
use engage::combat::IPhase;
use engage::combat::Side;
use engage::combat::ICombatRecordMethods;
use engage::combat::ISkillStackMethods;
use engage::combat::ISkillStack;
use engage::combat::IPhaseMethods;
use engage::combat::SkillStack;
use engage::combat::ICharacterMethods;
use engage::system::IObjectMethods;
use engage::app::ISkillArrayMethods;
use engage::app::SkillData_Categorys;
use engage::app::ITriggeredSkillListSetterMethods;
use engage::app::TriggeredSkillListSetter;
use engage::app::IMapSimpleBattle;
use engage::app::MapSimpleBattle;
use engage::app::SingletonClass_1;
use engage::app::BattleInfo;
use engage::app::BattleSceneList;
use engage::app::BattleSide_Type;
use engage::root::CombatGaugeController;
use engage::root::ICombatGaugeControllerMethods;
use engage::prelude::Cast;
use engage::app::Unit;
use engage::app::TriggeredSkillListSetter_ShowSkill;
use engage::app::ITriggeredSkillListSetter;
use engage::app::ITriggeredSkillListSetter_ShowSkill;
use engage::root::ICombatGaugeController;
use engage::app::IBattleScene;
use engage::app::IStructBase;
use engage::app::BattleScene_Result;
use engage::app::SkillData_Timings;
use engage::app::SkillData_Actions;
mod skills;

static mut IS_SESSION_ATTACK: bool = false;
static mut ACTIVE_SESSION_UNITS: Vec<SessionUnit> = Vec::new();

//I use this little guy to store useful information about a Unit & their role in the chain/session
#[derive(Clone)]
pub struct SessionUnit {
        pub equipped_sids: List_1<SkillData>,
        pub battle_info: BattleInfoSide,
        pub equipped_item: ItemData,
        pub original_index: i32,
        pub active_session: Option<SkillData>,
    }

//Is unit at advantage?
//Does unit have the Session Attack skill?
//gets the Skill data for that too ^
pub fn can_session (
    current: BattleInfoSide) -> (bool, bool, SkillData) {

    let has_advantage = is_advantage(current);
    let (has_skill, skill_data) = has_session_skill(current);

    return (has_advantage, has_skill, skill_data);
}

//Calculates various types of advantage
//Decided not to go with magic advantage becuase it isn't already a "thing" in Engage, and elemental weaknes ses ar more of an SMT thing anyways
pub fn is_advantage (
    current: BattleInfoSide) -> bool{

    let off_wep = current.m_unit_item().m_item();
    let def_wep = current.m_reverse().m_unit_item().m_item();
    
    let o_kind = off_wep.get_kind();
    //let o_attr = off_wep.get_weapon_attr();
    let d_kind = def_wep.get_kind();
    //let d_attr = def_wep.get_weapon_attr();

    let weapon_triangle = 
        (o_kind == ItemData_Kinds::sword() && d_kind == ItemData_Kinds::axe()) ||
        (o_kind == ItemData_Kinds::lance() && d_kind == ItemData_Kinds::sword()) ||
        (o_kind == ItemData_Kinds::axe() && d_kind == ItemData_Kinds::lance());
    /*
        let magic_triangle = //"triangle"
        (o_attr == ItemData_WeaponAttrs::fire() && d_attr == ItemData_WeaponAttrs::wind()) ||
        (o_attr == ItemData_WeaponAttrs::thunder() && d_attr == ItemData_WeaponAttrs::fire()) ||
        (o_attr == ItemData_WeaponAttrs::wind() && d_attr == ItemData_WeaponAttrs::thunder()) ||

        (o_attr == ItemData_WeaponAttrs::dark() && d_attr == ItemData_WeaponAttrs::light()) ||
        (o_attr == ItemData_WeaponAttrs::light() && d_attr == ItemData_WeaponAttrs::dark());
    */
    let efficacy = current.m_detail().is_efficacy();

    let advantage =
        weapon_triangle ||
        //magic_triangle ||
        efficacy;
    advantage
}

//does unit have SessionAttack Skill
pub fn has_session_skill (
    current: BattleInfoSide) -> (bool, SkillData){

    let skill_list = current.m_unit().m_mask_skill().m_list();
    for mut skill_entity in skill_list.iter(){
        let skill = skill_entity.get_skill();
        let sid = skill.m_prefixless_sid();
        if sid.to_string() == "SessionAttack" {
            return (true, skill);
        }
    }
    return (false, SkillData::null());
}

//get eligable units
pub fn get_session_units (
    info_list: List_1<BattleInfoSide>) -> Vec<SessionUnit> {
    
    let mut session_unit_list: Vec<SessionUnit> = Vec::new();

    for (index, list_unit) in info_list.iter().enumerate() {
        let this_unit = list_unit.m_unit();
        let skill_list = this_unit.m_equip_skill().m_list();
        
        let unit_equipped_skills = List_1::<SkillData>::new();
//goes through the list of a unit's skills and grabs the ones that match up to the skills defind in "skills.rs"
        for mut skill_ent in skill_list.iter(){
            let skill = skill_ent.get_skill();
            let my_sid = skill.m_prefixless_sid().to_string();           
            if let Some(_session_skill) = skills::SESSION_SKILLS.iter().find(|_session_skill| _session_skill.sid == my_sid){
                    unit_equipped_skills.add(skill);
                }
        }
        if unit_equipped_skills.size() > 0 {
            session_unit_list.push(SessionUnit {
                equipped_sids: unit_equipped_skills,
                battle_info: list_unit,
                equipped_item: list_unit.m_unit_item().m_item(),
                original_index: index as i32,
                active_session: None,
            });
        }
    }
    session_unit_list
}

//the next two functions are the ones that sort the units
//When a unit triggers a Session Attack, it looks for units that have an eligable followup skill
//Then we go through all the units in range and construct a list of "viable sessions"
//  and keep going to be sure the longest possible session chain was selected


//For example:
//  The initiator, Rafal, attacks at advantage w/ and axe.
//  Alear is equipped with a sword and has the "Axe Session" skill, he does the first follow-up.
//  Nel is equipped with a lance and has the "Sword Session" skill, she does the second follow-up.
//  Ivy is equipped with a tome and has the "Lance Session" skill, she does the third follow-up.
//  No one is in range with the "Tome Session" skill, so the Session Attack ends with Ivy

pub fn sort_session_attacks (
    current: BattleInfoSide, 
    chain_unit_list: List_1<BattleInfoSide>, 
    session_unit_list: Vec<SessionUnit>) -> List_1<BattleInfoSide> {
    unsafe {
        ACTIVE_SESSION_UNITS.clear();
    
        let mut candidate_list: Vec<SessionUnit> = Vec::new();
        let mut longest_list: Vec<SessionUnit> = Vec::new();

        //Gets the weapon of the unit who initiated combat, and checks if any of the chain-attack elligable allies have a skill that can follow it.
        let initiator_weapon_kind = current.m_unit_item().m_item().get_kind();
        
        let (can_follow, followable_units) = can_anyone_follow(&session_unit_list, initiator_weapon_kind);
        if can_follow{
            find_longest_session(
                        &session_unit_list,
                        &followable_units,
                        &mut candidate_list,
                        &mut longest_list,
                    );
        }

        //adds all the units in the longest valid chain to a List_1 that will be used to replace the original list from CalcChainAttackSides
        let new_chain_list = List_1::<BattleInfoSide>::new();
        for unit in &longest_list {
            new_chain_list.add(chain_unit_list.get_item(unit.original_index));
        }

        ACTIVE_SESSION_UNITS.extend(longest_list);
        new_chain_list
    }
}
pub fn find_longest_session(
    session_unit_list: &Vec<SessionUnit>,
    followable_units: &Vec <SessionUnit>, 
    candidate_list: &mut Vec<SessionUnit>, 
    longest_list: &mut Vec<SessionUnit>){

    for session_unit in followable_units.iter(){
        if candidate_list.iter().any(|unit| unit.original_index == session_unit.original_index) {
            continue;
        }

        candidate_list.push(session_unit.clone());

        let session_unit_weapon_kind = session_unit.equipped_item.get_kind();
        let (can_follow, followable_units) = can_anyone_follow(session_unit_list, session_unit_weapon_kind);
        if can_follow{
            find_longest_session(
                session_unit_list,
                &followable_units,
                candidate_list,
                longest_list,
            );
        }
        
        if candidate_list.len() > longest_list.len(){
            longest_list.clone_from(candidate_list);
        }
        candidate_list.pop();
    }
}


pub fn can_anyone_follow<'a>(
    session_unit_list: &Vec<SessionUnit>, 
    initiator_weapon_kind: ItemData_Kinds) -> (bool, Vec<SessionUnit>) {
    let mut original_list = session_unit_list.clone();
    let mut follow_units: Vec<SessionUnit> = Vec::new();

    for session_unit in original_list.iter_mut() {
        for skill in session_unit.equipped_sids.iter() {
            let sid = skill.m_prefixless_sid().to_string();
            if let Some(session_skill) = skills::SESSION_SKILLS.iter().find(
                |session_skill| session_skill.sid == sid
            ) {
                if session_skill.trigger_weapon_kind == initiator_weapon_kind.value {
                    session_unit.active_session = Some(skill);
                    follow_units.push(session_unit.clone());
                    break;
                }
            }
        }
    }
    if follow_units.len() > 0 {
        return (true, follow_units);
    }
    return (false, follow_units);
}
pub fn assign_skills(unit: SessionUnit) -> SkillData{
    let skill_data = unit.active_session.unwrap();
    let sid = skill_data.get_sid().to_string();
    let gui_sid = format!("{}GUI", sid);
    let new_skill_data = SkillData::read_skill(Il2CppString::new(&gui_sid));
    if new_skill_data.is_null(){
        println!("Failed to find {}", gui_sid);
    }
    return new_skill_data;
}
//Hooks
//don't know if there was a better way of doing this than just rewritting CalcOrders...
//All I'm doing here is near the end where I'm figuring out if we are in a session attack, then swapping the order from:
//  Chain Attack -> Regular Combat
//              to
//  Regular Combat -> Session Attack

#[unity::hook("App", "BattleCalculator", "CalcOrders")]
pub fn battlecalculator_calcorders(
    this: BattleCalculator,
    orders: BattleCalculator_OrderList,
    _method_info: OptionalMethod) -> bool {
    
    unsafe{
        ACTIVE_SESSION_UNITS.clear();
    }

    let orders_list = orders.base().m_list();
    let mut index_b = 1;

    loop {
        let index_a = index_b -1;

        if orders_list.count() <= index_a {
            return false;
        }

        let flag = this.m_flag();
        if (flag.m_value() & 16) != 0{
            orders.swap(index_a, index_b);
            flag.set_m_value(flag.m_value() & !16);
        }

        this.set_m_next_order_index(index_b);

        let order = orders_list.get(index_a);
        let side = order.side();
        
        let info = this.m_info();
        let sides = info.m_sides();
        let item = sides.get_item(0);

        let (unit_has_advantage, unit_has_skill, unit_session_skill) = can_session(item);
        let unit_can_session = unit_has_advantage && unit_has_skill;

//this stuff below is the only thing that really matters here (to me at least) 
//the rest is transcribed to the best of my ability from the ghidra decompiler
        if unit_can_session{
            unsafe {IS_SESSION_ATTACK = true;}
            
            //This is not a good way to handle forcing a chain attack!!!
            //While it functions correctly from a gameplay perspective, there are issues with the battle forecast UI.
            //Specifically the "Chain Attack -> Dmg x 2" thing on the UI is not updating in sync with changing between advantaged and non-advantaged weapons
            //I **assume** the issue is with the UI being updated before CalcOrders is being called but I have not personally confirmed that enough.
            
            //This whole mess is because I could not get a skill with the force chain attack flag to interact right with the efficacy and wep triangle conditions in Astra
            //xml my beloathed
            let skill_flags = unit_session_skill.get_flag();
            unit_session_skill.set_flag(SkillData_Flags {value: skill_flags.value | SkillData_Flags::force_chain_attack().value});

            if this.calc_orders_2(side) {
                return true;
            }
            if this.calc_chain_attack(side) {
                return true;
            }
        }
        else if unit_has_skill{
            unsafe {IS_SESSION_ATTACK = false;}
            let skill_flags = unit_session_skill.get_flag();
            unit_session_skill.set_flag(SkillData_Flags {value: skill_flags.value & !SkillData_Flags::force_chain_attack().value});
            if this.calc_chain_attack(side) {
                return true;
            }
            if this.calc_orders_2(side) {
                return true;
            }
        }
        else {
            unsafe {IS_SESSION_ATTACK = false;}
            if this.calc_chain_attack(side) {
                return true;
            }
            if this.calc_orders_2(side) {
                return true;
            }
        }
        index_b += 1;
    }
}

//If the units are sessioning, sort them sessions.
#[unity::hook("App", "BattleCalculator", "CalcChainAttackSides")]
pub fn battlecalculator_calcchainattacksides(
    this: BattleCalculator, 
    current: BattleInfoSide,
    method_info: OptionalMethod) -> List_1<BattleInfoSide> {

    let original = call_original!(this, current, method_info);

    if unsafe {IS_SESSION_ATTACK}{
        let session_unit_list = get_session_units(original);
        let new_list = sort_session_attacks(current, original, session_unit_list);
        new_list
    }
    else{
        original
    }
}

//This changes the text on the battle forcast. Not an elegant way to do this i guess
#[unity::hook("App", "MapBattleInfoSequenceAttack", "SetSceneResult")]
pub fn mapbattleinfosequenceattack_setsceneresult(
    this: MapBattleInfoSequenceAttack,
    offense: i32,
    defense: i32,
    method_info: OptionalMethod,) {    
    call_original!(this, offense, defense, method_info);
    if offense == 1 {
        if unsafe {IS_SESSION_ATTACK} {
            let txt = Mess::get("MID_MSG_POPUP_SESSIONATTACK");
            InfoUtil::try_set_text(this.m_offense_result(), txt);
        }
    }
}

#[unity::hook("App", "TriggeredSkillListSetter", "HideSkillDisplay")]
pub fn triggeredskilllistsetter_hideskilldisplay(
    this: TriggeredSkillListSetter,
    method_info: OptionalMethod,
) {
    println!("Before calling TriggeredSkillListSetter_HideSkillListDisplay");
    let og = call_original!(this, method_info);
    println!("Before calling TriggeredSkillListSetter_HideSkillListDisplay");
    og
}

#[unity::hook("", "CombatGaugeController", "SetupBattleAtk")]
pub fn combatgaugecontroller_setupbattleatk (
    this: CombatGaugeController,
    side_type: i32,
    info: BattleInfo,
    scene_list: BattleSceneList,
    side: BattleInfoSide,
    method_info: OptionalMethod,
) {
    println!("CombatGaugeController_SetupBattleAtk");
    call_original!(this, side_type, info, scene_list, side, method_info);
    println!("Call Original");
    println!("Scene list size: {}", scene_list.m_list().size());
    println!("Active session units: {}", unsafe { ACTIVE_SESSION_UNITS.len() });

    //this stuff is kinda... idk i don't know if it's the right way to do it but it's a way
    //So the BattleScene_List has a bunch of BattleScenes in it, and each unit in the battle (Offense, Deffense, Chain_Offense, etc)
    //Now each of these Scenes has a spot for a skill but the Chain Attack activating skills don't start appearing until a Unit's third scene
        //I *assume* this has something to do with skill.xml timing but that is an assumption based on no observed evidence.
    let mut waiting_for_check = false;
    let mut skip_number = 0;
    let mut current_chain_side = BattleSide_Type::none();
//Itterates through all the scenes until it finds a scene with the BattleSide_Type "chain_offense[1-24]"
    for (index, scene) in scene_list.m_list().iter().enumerate(){
        println!("Scene index: {}", index);
        let side = scene.m_side();
        println!("Scene side: {}", side.value);
        let is_chain = check_is_chain(side);
        println!("Is chain: {}", is_chain);
        if !waiting_for_check {
            if is_chain {
                waiting_for_check = true;
                skip_number = 2;
                current_chain_side = side;
            }
            continue;
        }
//Then, we skip ahead two spots
        println!("Waiting: {}, Skip count: {}", waiting_for_check, skip_number);
        if skip_number > 0 {
            skip_number -= 1;
            println!("Skipping scene. Remaining: {}", skip_number);
            continue;
        }
//Then... we keep going looking for a scene with no skill assigned yet
        let skill_index = scene.m_skill();
        println!("Scene skill index: {}", skill_index);

        if skill_index != 0 {
            waiting_for_check = false;
            continue;
        }
//And then we add the skill (if there's a free spot, if there are too many skills already )
        println!("Looking for session unit at index: {}", index);

        let scene_unit = match find_unit_at_index(side.value) {
            Some(unit) => {
                println!("Found session unit.");
                unit
            },
            None => {
                println!("No session unit found at index: {}", index);
                continue;
            }
        };
        let skill = assign_skills(scene_unit);
        if !skill.is_null(){
            println!("Active session skill index: {}", skill.index());
            scene.set_m_skill(skill.index());
            println!("Assigned scene skill.");
        }
        else{
            println!("Session unit has no active skill."); 
        }
    }
}
pub fn find_unit_at_index(scene_type: i32) -> Option<SessionUnit> {
    unsafe{
        println!("Scene Type: {}", scene_type);
        println!("Session Unit Indecies:");
        for s in ACTIVE_SESSION_UNITS.iter(){
            println!("{}", s.original_index);
        }

        if let Some(session_unit) = ACTIVE_SESSION_UNITS.iter().find(|session_unit| (session_unit.original_index + 2) == scene_type){
            return Some(session_unit.clone());
        }
    }
    None
}
pub fn check_is_chain(side: BattleSide_Type) -> bool {
    let is_chain = [
        BattleSide_Type::chain_offense1(),
        BattleSide_Type::chain_offense2(),
        BattleSide_Type::chain_offense3(),
        BattleSide_Type::chain_offense4(),
        BattleSide_Type::chain_offense5(),
        BattleSide_Type::chain_offense6(),
        BattleSide_Type::chain_offense7(),
        BattleSide_Type::chain_offense8(),
        BattleSide_Type::chain_offense9(),
        BattleSide_Type::chain_offense10(),
        BattleSide_Type::chain_offense11(),
        BattleSide_Type::chain_offense12(),
        BattleSide_Type::chain_offense13(),
        BattleSide_Type::chain_offense14(),
        BattleSide_Type::chain_offense15(),
        BattleSide_Type::chain_offense16(),
        BattleSide_Type::chain_offense17(),
        BattleSide_Type::chain_offense18(),
        BattleSide_Type::chain_offense19(),
        BattleSide_Type::chain_offense20(),
        BattleSide_Type::chain_offense21(),
        BattleSide_Type::chain_offense22(),
        BattleSide_Type::chain_offense23(),
        BattleSide_Type::chain_offense24(),
    ].iter().any(|kind| kind.value == side.value);
    is_chain
}

#[unity::hook("App", "TriggeredSkillListSetter.ShowSkill", "Show")]
pub fn triggeredskilllistsettershowskill_show(
    this: TriggeredSkillListSetter_ShowSkill,
    data: SkillData,
    time: f32,
    method_info: OptionalMethod,
){
    let sd = this.m_data();
    if !sd.is_null(){
        println!("Show Skill: {}", sd.get_name().to_string());
    }
    if !data.is_null(){
        println!("Skill Data: {}", data.get_name().to_string());
    }
    call_original!(this, data, time, method_info);
}

#[unity::hook("App", "BattleCalculator", "CalcActiveSkill")]
pub fn battlecalculator_calcactiveskill2(
    this: BattleCalculator,
    timing: SkillData_Timings,
    action: SkillData_Actions,
    current: BattleInfoSide,
    method_info: OptionalMethod,
) -> BattleScene_Result {
    call_original!(this, timing, action, current, method_info)
}

#[unity::hook("App", "BattleCalculator", "AddSkillScene")]
pub fn battlecalculator_addskillscene(
    this: BattleCalculator,
    skill: SkillData,
    action: SkillData_Actions,
    current: BattleInfoSide,
    method_info: OptionalMethod,
) -> BattleScene_Result {
    unsafe {
        let unit = current.m_unit().get_name();
        let skill_name = skill.get_name();
        //println!("Unit: {}", unit.to_string());
        //println!("AddSkillScene: {}", skill_name.to_string());
        if ACTIVE_SESSION_UNITS.is_empty(){
            println!("Active Session Units is empty.");
        }
        else {
            if let Some(session_unit) = ACTIVE_SESSION_UNITS.iter().find(|session_unit| (session_unit.battle_info.m_unit().get_pid()) == current.m_unit().get_pid()){
                println!("{} is in ACTIVE_SESSION_UNITS.", unit.to_string());
                if session_unit.active_session.unwrap().get_sid() == skill.get_sid(){
                    println!("{} is an active session skill.", skill_name);
                }
                else {
                    println!("{} is not relevant.", skill_name);
                    let dummy = BattleScene_Result::none();
                    return dummy;
                }
            }
        }
        println!("Calling AddSkillScene for {} and {}.", unit.to_string(), skill_name);
        call_original!(this, skill, action, current, method_info)  
    }
}

#[skyline::main(name = "session_attacks")]
pub fn main() {
    //skyline::install_hook!(triggeredskilllistsettershowskill_show);
    
    //skyline::install_hook!(combatgaugecontroller_setupbattleatk);
    //skyline::install_hook!(triggeredskilllistsetter_hideskilldisplay);
    skyline::install_hook!(mapbattleinfosequenceattack_setsceneresult);
    skyline::install_hook!(battlecalculator_calcorders);
    skyline::install_hook!(battlecalculator_calcchainattacksides);
    skyline::install_hook!(battlecalculator_addskillscene);
}