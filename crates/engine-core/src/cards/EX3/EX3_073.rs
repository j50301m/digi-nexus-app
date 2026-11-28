//! EX3-073 Imperialdramon: Fighter Mode（インペリアルドラモン：ファイターモード） — Purple/Red Digimon, Lv.6, DP 13000, play cost 13, Mega,
//! [Ancient Dragonkin], Virus, rarity SR.
//! Digivolve: (printed) Purple/Red Lv.5: Cost 5 (§4-24 dual-colour = TWO single-colour OR lines);
//!            (special) [Digivolve]2 if name contains [Dragon Mode].
//! Effect: [Special Digivolution Condition] [Digivolve]2 if name contains [Dragon Mode]
//!         ＜Piercing＞
//!         [When Digivolving] By returning 1 [Imperialdramon: Dragon Mode] from this Digimon's
//!         digivolution cards to the bottom of its owner's deck, none of your opponent's [Security]
//!         effects can activate for the turn.
//!         [On Deletion] You may play 1 [Wormmon] and 1 [Veemon] from your trash without paying the
//!         costs.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: printed Purple/Red Lv.5 cost 5 = §4-24 colour OR → two single-colour lines; special
//!   name line `[Digivolve]2 if name contains [Dragon Mode]` = `DigivolveReq { cost: 2, name: "ドラゴンモード" }`.
//! - properties: ＜Piercing＞ (`Property::Piercing`, §16-7).
//! - effect[0] M5 `[When Digivolving]`: an OPTIONAL §15-7 cost — "By returning 1
//!   [Imperialdramon: Dragon Mode] from this Digimon's digivolution cards to the bottom of its owner's
//!   deck" (a labeled yes/no gate, offered only when such an under-card exists) → `Op::
//!   ReturnDigivolutionCardToHand { to_deck_bottom: true }` + `Op::SuppressOpponentSecurityEffects {
//!   player: controller }` ("none of your opponent's [Security] effects can activate for the turn"; the
//!   controller is the SUPPRESSOR — the flag clears at the suppressor's own turn end).
//! - effect[1] `[On Deletion]`: two independent "you may play 1 … free" clauses from the trash — each a
//!   labeled yes/no gate then a mandatory pick (`common::play_one_card_from_zones_gated`), for a
//!   [Wormmon] then a [Veemon]. Same-zone (trash) plays are ordered high→low index (EX2-012 idiom) so
//!   the first play doesn't shift the second's index.

use crate::card_query::catalog::ex3_073 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_073::PLAY_VEEMON_GATE;
use crate::decision::prompt::catalog::ex3_073::PLAY_WORMMON_GATE;
use crate::decision::prompt::catalog::ex3_073::SUPPRESS_COST_PICK;
use crate::decision::prompt::catalog::ex3_073::SUPPRESS_GATE;

fn is_wormmon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_WORMMON.matches(&d)
}
fn is_veemon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_VEEMON.matches(&d)
}
fn is_dragon_mode(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex3_073::NAME_EXACT_1.matches(&d)
}

/// M5 `[When Digivolving]`: by returning 1 [Imperialdramon: Dragon Mode] under-card to the deck bottom,
/// suppress every opponent [Security] effect for the turn.
static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUPPRESS_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: is_dragon_mode,
        prompt: &SUPPRESS_COST_PICK,
        to_deck_bottom: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::SuppressOpponentSecurityEffects {
                player: ctx.controller,
            },
        ]))
    }),
});

/// `[On Deletion]`: you may play 1 [Wormmon] and 1 [Veemon] from your trash without paying the costs.
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    let zones = &[Zone::Trash];
    let mut ops: Vec<Op> = Vec::new();
    if let Outcome::Sequence(o) =
        play_one_card_from_zones_gated(ctx, zones, is_wormmon, &PLAY_WORMMON_GATE)?
    {
        ops.extend(o);
    }
    if let Outcome::Sequence(o) =
        play_one_card_from_zones_gated(ctx, zones, is_veemon, &PLAY_VEEMON_GATE)?
    {
        ops.extend(o);
    }
    // Both picks index the SAME pre-op trash — remove the HIGHER trash index first so the lower stays
    // valid (EX2-012 high→low idiom).
    ops.sort_by_key(|op| match op {
        Op::PlayCardFromZone { index, .. } => std::cmp::Reverse(*index),
        _ => std::cmp::Reverse(usize::MAX),
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-073",
    name: "インペリアルドラモン：ファイターモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // Printed Purple/Red Lv.5 cost 5 = §4-24 colour OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // Special: [Digivolve]2 if name contains [Dragon Mode].
        DigivolveReq {
            cost: 2,
            name: Some("ドラゴンモード"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGONKIN],
    properties: &[Property::Piercing],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By returning 1 [Imperialdramon: Dragon Mode] from this Digimon's digivolution cards to the bottom of its owner's deck, none of your opponent's [Security] effects can activate for the turn.",
                "【進化時】このデジモンの進化元から、「インペリアルドラモン：ドラゴンモード」1枚をデッキの下に戻すことで、このターンの間、相手の【セキュリティ】効果全ては発揮しない。",
                "【進化時】從此數碼寶貝的進化元中，將1張「帝皇龍甲獸：龍型態」放回卡組下面，在這個回合，對方的",
                "【进化时】可从此数码宝贝的进化源中，将1张“帝皇龙甲兽：龙形态”放回到卡组最下方，本回合中，对方的所有【安防】效果不发动。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Wormmon] and 1 [Veemon] from your trash without paying the costs.",
                "【消滅時】自分のトラッシュから、「ワームモン」と「ブイモン」1枚ずつをコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，「蟲蟲獸」和「V仔獸」各1張不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张“虫虫兽”和1张“V仔兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.5 named "Imperialdramon: Dragon Mode" (the special cost-2 source + the M5 cost card).
    static DRAGON_MODE_CARD: CardDef = CardDef {
        number: "T-DM",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ANCIENT_DRAGONKIN],
        ..CardDef::EMPTY
    };
    static WORMMON: CardDef = CardDef {
        number: "T-WORM",
        name: "ワームモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A minimal opponent [Security] Option: on a §13 check it draws 1 for its owner (the defender).
    static SEC_DRAW: CardDef = CardDef {
        number: "T-SEC",
        name: "SecDrawOption",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // A minimal opponent Security DIGIMON whose [Security] effect is at END OF BATTLE (§13-1-8-3):
    // after it battles the checker, it draws 1 for its owner (the defender). Low DP so the checker wins
    // and survives, so the end-of-battle window is reached.
    static SEC_EOB: CardDef = CardDef {
        number: "T-SECB",
        name: "SecEobmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::SecurityEndOfBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // ＜Piercing＞ printed + the digivolve lines: two single-colour Lv.5 cost-5 lines + the [Dragon Mode]
    // name cost-2 line (never a dual-colour AND line).
    #[test]
    fn piercing_and_digivolve_lines() {
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 5 && r.level == Some(5))
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 5 && r.level == Some(5))
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ドラゴンモード") && r.cost == 2)
        );
    }

    // M5 [When Digivolving]: digivolve IF:FM off [Imperialdramon: Dragon Mode] (the cost-2 name line);
    // pay the cost → the Dragon Mode under-card goes to the deck bottom AND the suppression flag is set.
    #[test]
    fn when_digivolving_returns_dragon_mode_and_suppresses() {
        let reg = Registry::new(vec![&CARD, &DRAGON_MODE_CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-DM"], false)); // the [Dragon Mode] source
        g.players[0].hand = vec!["EX3-073".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 draw + a bottom marker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Two matching lines (cost 2 [Dragon Mode] name line, cost 5 Purple Lv.5): pick the
                // cost-2 name line (sorted-ascending labels → index 0).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the M5 cost
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-DM"),
            "the [Dragon Mode] under-card was returned to the deck bottom"
        );
        let idm = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("IF:FM");
        assert_eq!(
            idm.stack(),
            &["EX3-073".to_string()],
            "IF:FM keeps only its top now"
        );
        assert_eq!(
            c.security_effects_suppressed_by,
            Some(0),
            "M5: the opponent's [Security] effects are suppressed by p0 for the turn"
        );
    }

    // With the M5 flag live, a checked opponent [Security] effect does NOT activate.
    #[test]
    fn suppressed_security_effect_does_not_activate() {
        let reg = Registry::new(vec![&CARD, &SEC_DRAW, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.security_effects_suppressed_by = Some(0); // p0 is the suppressor
        g.players[0].battle.push(inst(1, &["T-FILL"], false)); // the attacker
        g.players[1].security = vec!["T-SEC".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].hand.is_empty(),
            "the [Security] draw effect was suppressed (no draw)"
        );
        assert!(
            !c.players[1].security.iter().any(|x| x == "T-SEC"),
            "the security card was still trashed by the check"
        );
    }

    // CONTROL: without the M5 flag, the same [Security] effect DOES activate (the defender draws 1).
    #[test]
    fn security_effect_activates_without_suppression() {
        let reg = Registry::new(vec![&CARD, &SEC_DRAW, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"], false));
        g.players[1].security = vec!["T-SEC".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[1].hand.len(),
            1,
            "without suppression the [Security] draw effect activates"
        );
    }

    // M5 covers BOTH timing windows: a checked Security Digimon's `[Security]` effect at the END of the
    // §13-1-8-3 battle (`When::SecurityEndOfBattle`) is ALSO suppressed. Attacker (p0 BIG) beats the
    // Security Digimon, reaching the end-of-battle window; under the M5 flag the defender does NOT draw.
    #[test]
    fn suppressed_security_end_of_battle_effect_does_not_activate() {
        let reg = Registry::new(vec![&CARD, &SEC_EOB, &BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.security_effects_suppressed_by = Some(0); // p0 is the suppressor
        g.players[0].battle.push(inst(1, &["T-BIG"], false)); // a 15000-DP attacker (survives the battle)
        g.players[1].security = vec!["T-SECB".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[1].hand.is_empty(),
            "M5: the Security Digimon's END-OF-BATTLE [Security] effect was suppressed (no draw)"
        );
    }

    // CONTROL: without the M5 flag, the SAME end-of-battle [Security] effect DOES draw — proving the
    // setup genuinely reaches the end-of-battle window (so the suppressed test above bites on a revert).
    #[test]
    fn security_end_of_battle_effect_activates_without_suppression() {
        let reg = Registry::new(vec![&CARD, &SEC_EOB, &BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BIG"], false));
        g.players[1].security = vec!["T-SECB".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[1].hand.len(),
            1,
            "without suppression the end-of-battle [Security] effect activates (defender draws 1)"
        );
    }

    // [On Deletion]: IF:FM lost in battle → its owner may free-play a [Wormmon] AND a [Veemon] from trash.
    #[test]
    fn on_deletion_plays_wormmon_and_veemon_from_trash() {
        let reg = Registry::new(vec![&CARD, &WORMMON, &VEEMON, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks p0's IF:FM
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // on p1's side so the turn doesn't end on the attack
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-073"], true)); // suspended → a legal attack target
        g.players[0].trash = vec!["T-WORM".into(), "T-VEE".into()];
        g.players[1].battle.push(inst(2, &["T-BIG"], false)); // 15000 attacker deletes 13000 IF:FM
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "IF:FM was deleted in battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WORM")),
            "[On Deletion] free-played the [Wormmon] from trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VEE")),
            "[On Deletion] free-played the [Veemon] from trash"
        );
    }

    // A SECOND [Imperialdramon: Dragon Mode] printing — so a test can tell which one was returned.
    static DRAGON_MODE_CARD2: CardDef = CardDef {
        number: "T-DM2",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ANCIENT_DRAGONKIN],
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO [Imperialdramon: Dragon Mode] digivolution cards, WHICH one pays
    // is the player's choice. Slot 0 is a non-qualifying filler, so the second candidate is the
    // THIRD slot — an answer read as a slot index would return the wrong card.
    #[test]
    fn the_player_chooses_which_dragon_mode_pays_the_suppression() {
        let reg = Registry::new(vec![&CARD, &DRAGON_MODE_CARD, &DRAGON_MODE_CARD2, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-DM", "T-DM2"], false));
        g.players[0].hand = vec!["EX3-073".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    candidates = options.clone();
                    e.answer_choice(Answer::Indices(vec![1])) // the SECOND [Dragon Mode]
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["T-DM".to_string(), "T-DM2".to_string()],
            "both [Dragon Mode] digivolution cards were offered"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-DM2"),
            "the [Dragon Mode] the player chose went to the deck bottom"
        );
        let idm = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            idm.stack().contains(&"T-DM".to_string()),
            "the candidate the player did NOT choose stayed under it"
        );
    }
}
