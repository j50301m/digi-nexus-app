//! BT24-062 MasterBlimpmon.
//! digimon; black, blue; play cost 7; level 5; DP 7000.
//! Traits: Machine, Iliad, TS.
//! Form: Ultimate. Attribute: Data.
//! Digivolve:
//! black/blue Lv.4: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Machine]/[Cyborg]/[TS] trait: Cost 3
//! ＜Blocker＞ ＜Armor Purge＞[End of Attack] [End of Opponent's Turn] [Once per Turn] You may play 1 play cost 5 or lower card with the [Machine], [Cyborg] or [TS] trait from this Digimon's digivolution cards without paying the cost.
//! [Special Play Condition] Assembly -2: [Blimpmon]/Tamer card w/[TS] traitWhen this would be played, by placing the specified cards from the trash under it, reduce the play cost.
//! Inherited:
//! [Your Turn] This Digimon's attack target can't change.
//! Security:
//! None.

use crate::card_query::catalog::bt24_062 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_062::PLAY_UNDER_GATE;
use crate::decision::prompt::catalog::bt24_062::PLAY_UNDER_PICK;

/// The Assembly slot predicate: the card NAMED [Blimpmon] (§2-3-1-2) OR a Tamer card with the [TS] trait.
/// The OR of a name-match with a card-TYPE+trait match — the reason `AssemblySlot::is` is a `fn`.
fn blimpmon_or_ts_tamer(def: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&def)
        || (def.printed_card_type() == CardType::Tamer
            && crate::card_query::catalog::bt24_062::TRAIT_EXACT_1.matches(&def))
}

/// A play-cost ≤5 [Machine]/[Cyborg]/[TS] Digimon-or-Tamer card (the under-card `accept`).
fn is_machine_cyborg_ts_playable(d: LiveCard<'_>) -> bool {
    matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
        && d.is_play_cost_at_most(5)
        && (crate::card_query::catalog::bt24_062::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt24_062::TRAIT_EXACT_3.matches(&d)
            || crate::card_query::catalog::bt24_062::TRAIT_EXACT_1.matches(&d))
}

/// `[End of Attack][End of Opponent's Turn][OPT]` (M9 combined-when): play 1 play-cost ≤5
/// [Machine]/[Cyborg]/[TS] card from this Digimon's digivolution cards free.
fn end_of_attack_or_opp_turn_play_under(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The [End of Attack] half is subject-keyed to the attacker; the [End of Opponent's Turn] half
    // is the non-turn-player broadcast (no subject — already scoped to the controller).
    match ctx.event.clone() {
        Event::AttackEnded { attacker } => {
            if attacker != me {
                return Ok(Outcome::Nothing);
            }
        }
        Event::OpponentTurnEnded => {}
        _ => return Ok(Outcome::Nothing),
    }
    let accept = |d: LiveCard<'_>| is_machine_cyborg_ts_playable(d);
    if !any_under_card(ctx, me.clone(), accept) {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_UNDER_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_cards_where_prompt(&me, accept, 1, 1, &PLAY_UNDER_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let stack_index = card.position();
        let is_tamer = ctx
            .game
            .instance(&card.host())
            .and_then(|inst| inst.under(ctx.registry, stack_index))
            .is_some_and(|d| d.printed_card_type() == CardType::Tamer);
        Ok(Outcome::Sequence(vec![if is_tamer {
            Op::PlayUnderCardAsTamer {
                card,
                payment: Payment::WithoutPaying,
            }
        } else {
            Op::PlayUnderCardAsDigimon {
                card,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-062",
    name: "マスターブリンプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 dual colour = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Machine]/[Cyborg]/[TS] trait: Cost 3 (three OR lines).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["マシーン型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["サイボーグ型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Blocker, Property::ArmorPurge],
    // [Special Play Condition] Assembly -2: [Blimpmon]/Tamer card w/[TS] trait (§7-3-1, count 1).
    assembly: Some(AssemblyReq {
        discount: 2,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: blimpmon_or_ts_tamer,
            count: 1,
        }]),
        distinct_names: false,
    }),
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[End of Attack] [End of Opponent's Turn] [Once per Turn]",
            "【アタック終了時】【相手のターン終了時】[ターンに1回]",
            "【攻擊結束時】【對方回合結束時】［每回合1次］",
            "【攻击结束时】【对方的回合结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Attack] [End of Opponent's Turn] [Once per Turn] You may play 1 play cost 5 or lower card with the [Machine], [Cyborg] or [TS] trait from this Digimon's digivolution cards without paying the cost.",
            "【アタック終了時】【相手のターン終了時】[ターンに1回]このデジモンの進化元から、特徴に「マシーン型」/「サイボーグ型」/「TS」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場できる。",
            "【攻擊結束時】【對方回合結束時】［每回合1次］從此數碼寶貝的進化元中，1張擁有「機械型」/「生化型」/「TS」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
            "【攻击结束时】【对方的回合结束时】[每回合1次]可以从此数码宝贝的进化源中，不支付费用登场1张拥有“机械型”/“改造型”/“TS”特征且登场费用不高于5的卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfAttackOrEndOfOpponentTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| end_of_attack_or_opp_turn_play_under(ctx),
        },
    )],
    // The printed `[Inherited] [Your Turn] This Digimon's attack target can't change`
    // box, in the one shared spelling (§11-2-7-2/3, Q6081 — bars EVERY switch, not just a block).
    persistent: &[INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A play-cost-5 [Machine] Digimon under-card (the play-under target).
    static MACH5: CardDef = CardDef {
        number: "T-MACH5",
        name: "Machfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // A [TS] Tamer under-card (plays as a Tamer).
    static TS_TAMER: CardDef = CardDef {
        number: "T-TSTAM",
        name: "Tstamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A [Blimpmon]-named trash card (an Assembly slot material).
    static BLIMPMON: CardDef = CardDef {
        number: "T-BLIMP",
        name: "ブリンプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn static_shape() {
        // Dual colour → two single-colour lines; three trait lines.
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert_eq!(
            CARD.digivolve
                .iter()
                .filter(|r| r.traits == ["マシーン型"])
                .count(),
            1
        );
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::ArmorPurge));
        // Assembly: flat discount 2, one slot count 1 accepting the [Blimpmon]-or-TS-Tamer OR.
        let asm = CARD.assembly.as_ref().expect("assembly");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 2);
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].count, 1);
        assert!(
            (slots[0].is)(LiveCard::loose(&BLIMPMON)),
            "the [Blimpmon] name fills the slot"
        );
        assert!(
            (slots[0].is)(LiveCard::loose(&TS_TAMER)),
            "a [TS] Tamer fills the slot"
        );
        assert!(
            !(slots[0].is)(LiveCard::loose(&MACH5)),
            "a plain [Machine] Digimon does NOT"
        );
    }

    // M1 Assembly: play MasterBlimpmon from hand by placing a [Blimpmon] from the trash underneath;
    // pay play cost 7 − 2 = 5.
    #[test]
    fn assembly_places_trash_material_and_flat_discounts() {
        let reg = Registry::new(vec![&CARD, &BLIMPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // pay 5 → 0
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-062".into()];
        g.players[0].trash = vec!["T-BLIMP".into()];
        let mut e = Engine::new(g, &reg);
        // The Assembly is one of p0's legal actions; drive it directly (it resolves with no
        // decision → StepResult::Idle).
        let mut r = e.act(Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: vec![0],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let inst0 = c.players[0].battle.first().expect("MasterBlimpmon landed");
        assert_eq!(
            inst0.stack(),
            vec!["T-BLIMP".to_string(), "BT24-062".into()],
            "the [Blimpmon] material is underneath, the Assembly card on top"
        );
        assert!(c.players[0].trash.is_empty(), "the material left the trash");
        assert_eq!(c.memory, 0, "play cost 7 − 2 = 5 paid (5 − 5 = 0)");
    }

    // M9 [End of Attack] half: after MasterBlimpmon attacks, it may play a play-cost-5 [Machine]
    // under-card free; a SECOND attack the same turn does NOT re-fire (one OPT key).
    // An inert security Option: no [Security] effect, no battle — the check just trashes it,
    // so the attack no longer wins outright (§1-2 would end the game before [End of Attack]).
    static SEC_INERT_TSEC062: CardDef = CardDef {
        number: "T-SEC062",
        name: "T-SEC062",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    #[test]
    fn end_of_attack_plays_machine_under_card_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &MACH5, &OPP, &SEC_INERT_TSEC062]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // MasterBlimpmon with a [Machine] under-card (the play-under source).
        g.players[0]
            .battle
            .push(inst(1, &["T-MACH5", "BT24-062"], false));
        g.players[1].security = vec!["T-SEC062".into()]; // keep the game undecided
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-MACH5".to_string()]),
            "the [Machine] under-card was played as its own Digimon"
        );
        // A second attack the same turn: the single OPT key is spent → no second play.
        let mut g2 = c.clone();
        if let Some(inst) = g2.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            inst.suspended = false;
        }
        let before = g2.players[0].battle.len();
        let mut e2 = Engine::new(g2, &reg);
        let mut r = e2.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e2.answer_choice(Answer::Bool(true));
        }
        let c2 = e2.committed();
        assert_eq!(
            c2.players[0].battle.len(),
            before,
            "the [Once Per Turn] key is spent — the second attack-end did NOT play another under-card"
        );
    }

    #[test]
    fn inherited_lock_prevents_a_block_in_an_actual_attack() {
        let blocker = crate::cards::card("ST1-07").unwrap();
        let reg = Registry::new(vec![&CARD, &MACH5, &OPP, blocker]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-062", "T-MACH5"], false));
        g.players[1].battle.push(inst(2, &["T-OPP"], true));
        g.players[1].battle.push(inst(3, &["ST1-07"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 2));
        assert!(
            !e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
    }

    // Inherited [Your Turn] "attack target can't change": a CONTINUOUS persistent on
    // the carrier, live only on the controller's turn. The switch-refusal behaviour itself is
    // engine-tested at `sim::attack_retarget_restrictions_tests`; here we assert the box is the shared lock AND that
    // `[Your Turn]` gates it — the retired `[When Attacking]` wiring emitted the op unconditionally.
    #[test]
    fn inherited_lock_is_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &MACH5]);
        let mut g = Game::new();
        g.turn = 0; // controller's (p0's) turn
        g.players[0]
            .battle
            .push(inst(1, &["BT24-062", "T-MACH5"], false));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "[Your Turn] the §11-2-7-2/3 attack-target lock is live"
        );
        g.turn = 1; // opponent's turn → [Your Turn] is inactive
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "inactive on the opponent's turn"
        );
    }
}
