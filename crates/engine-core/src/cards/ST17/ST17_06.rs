//! ST17-06 Rapidmon（ラピッドモン） — Green/Yellow Digimon, Lv.4, DP 7000, play cost 7, Armor Form, [Holy Warrior],
//! Vaccine.
//! Digivolve: Green Lv.3: Cost 4 / Yellow Lv.3: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Terriermon] in name: Cost 3
//!         ＜Blocker＞ ＜Armor Purge＞
//!         [All Turns][Once Per Turn] When this Digimon becomes suspended, 1 of your opponent's
//!           Digimon and all of their Security Digimon get -4000 DP until the end of their turn.
//! Inherited: [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st17_06::DEBUFF_PROMPT;

fn when_suspended_debuff(ctx: &Ctx) -> RunResult {
    // "When THIS Digimon becomes suspended" — the broadcast event must name self.
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let dur = until_their_turn_end(ctx);
    let mut ops = Vec::new();
    // "1 of your opponent's Digimon … get -4000 DP" (mandatory if a target exists).
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PROMPT)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -4000,
            duration: dur.clone(),
        });
    }
    // "… and all of their Security Digimon get -4000 DP" (the whole opponent security stack).
    ops.push(Op::ModifySecurityDp {
        player: opp,
        delta: -4000,
        duration: dur,
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "ST17-06",
    name: "ラピッドモン",
    card_type: CardType::Digimon,
    form: Form::Armor,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("テリアモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
    properties: &[Property::Blocker, Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】［ターンに1回］",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon becomes suspended, 1 of your opponent's Digimon and all of their Security Digimon get -4000 DP until the end of their turn.",
            "【お互いのターン】［ターンに1回］このデジモンがレストしたとき、相手のターン終了まで、相手のデジモン1体と相手のセキュリティデジモン全てをDP-4000。",
            "【雙方回合】［每回合1次］此數碼寶貝休息時，在對方回合結束前，對方1隻數碼寶貝和對方安全區數碼寶貝全體的DP值-4000。",
            "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，直到对方的回合结束为止，对方1只数码宝贝和对方所有安防数码宝贝的DP-4000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_suspended_debuff(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC_OPT: CardDef = CardDef {
        number: "T-SEC",
        name: "Secopt",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn becoming_suspended_debuffs_opponent_digimon_4000() {
        // Rapidmon attacks the PLAYER (no battle on the debuff target). Becoming suspended fires its
        // WhenSuspended → the opponent's field Digimon (5000) drops to 1000 and survives.
        let reg = Registry::new(vec![&CARD, &OPP, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["ST17-06"]));
        g.players[1].battle.push(stack_of(2, &["T-OPP"])); // the debuff target (not attacked)
        g.players[1].security = vec!["T-SEC".into()]; // 1 Option security → checked + trashed, no battle
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2])); // the WhenSuspended debuff target
        }
        crate::persistent_test_support::assert_dp_zero_boundary(e.committed(), &reg, 2, 1000);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            1000,
            "5000 − 4000 = 1000 (survives)"
        );
    }

    #[test]
    fn armor_purge_trashes_top_card_to_survive_a_lost_battle() {
        // Rapidmon (7000) over a Lv.3 attacks a 12000 opponent. Its WhenSuspended debuff lowers the
        // opponent to 8000 — still > 7000, so Rapidmon LOSES the battle and would be deleted; ＜Armor
        // Purge＞ trashes its top card (Rapidmon) to survive as the Lv.3 beneath.
        let reg = Registry::new(vec![&CARD, &LV3, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["T-LV3", "ST17-06"]));
        g.players[1].battle.push({
            let mut i = stack_of(2, &["T-BIG"]);
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        // Decisions: the WhenSuspended debuff target (the opponent), then the ＜Armor Purge＞ yes/no.
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Rapidmon's top card was trashed; the instance survives as the Lv.3 (alive, 2000 DP).
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"ST17-06".to_string()),
            "Armor Purge trashed the Rapidmon top card"
        );
        let inst = e.committed().players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            inst.and_then(|i| i.stack_top()).map(String::as_str),
            Some("T-LV3"),
            "the instance survives as the Lv.3 beneath"
        );
    }

    #[test]
    fn armor_purge_on_a_single_card_stack_trashes_it_and_removes_the_instance() {
        // The empty-stack ＜Armor Purge＞ branch: a naked Rapidmon (no digivolution cards) pays by
        // trashing its only card → the now-empty instance leaves the field to the trash (no panic).
        let reg = Registry::new(vec![&CARD, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["ST17-06"])); // single-card Rapidmon
        g.players[1].battle.push({
            let mut i = stack_of(2, &["T-BIG"]);
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the empty instance left the field"
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"ST17-06".to_string()),
            "the trashed top card is in the trash"
        );
    }
    #[test]
    fn inherited_dp_raises_rule_deletion_boundary_while_suspended() {
        let reg = Registry::new(vec![&CARD, &LV3]);
        let mut g = Game::new();
        let mut host = Instance::new(1, vec![CARD.number.into(), LV3.number.into()]);
        host.suspended = true;
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_dp_zero_boundary(
            &g,
            &reg,
            1,
            LV3.dp.test_value() + 1000,
        );
    }
}
