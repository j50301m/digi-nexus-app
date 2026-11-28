//! EX11-001 Koromon（コロモン） — Digi-Egg / Red / Lv.2 / In-Training / [Lesser]/[LIBERATOR].
//! Number: EX11-001 · Name: Koromon · Card Type: Digi-Egg · Colour: Red · Level: 2 · DP: — ·
//!   Cost: — · Attribute: — · Form: In-Training · Traits: [Lesser]/[LIBERATOR].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [When Attacking] [Once Per Turn] This Digimon may digivolve into a Digimon card with
//!     [Tyrannomon] in its name or the [Dinosaur] trait in the hand.
//! [Security] (none)
//!
//! References: Q5787, §15-4.

use crate::card_query::catalog::ex11_001 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_001::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex11_001::DIGIVOLVE_PICK;

/// A hand digivolve TARGET: a Digimon card with [Tyrannomon] in its name OR the [Dinosaur] trait.
fn tyrannomon_name_or_dinosaur(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_TYRANNOMON.matches(&d)
            || crate::card_query::catalog::ex11_001::TRAIT_EXACT_1.matches(&d))
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Hand candidates: a [Tyrannomon]-name / [Dinosaur] Digimon the host can digivolve into.
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex11_001::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &tyrannomon_name_or_dinosaur,
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pick) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pick) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index,
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::ex11_001::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-001",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] This Digimon may digivolve into a Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait in the hand.",
            "【アタック時】[ターンに1回]このデジモンを手札の名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカードに進化できる。",
            "【攻擊時】［每回合1次］此數碼寶貝可以進化成手牌中名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡。",
            "【攻击时】[每回合1次]可以将此数码宝贝进化成手牌中的名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 Red host (over Koromon) that may digivolve into a Lv.4 target via a Red Lv.3 line.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // A [Dinosaur]-trait Lv.4 hand target with a printed Red Lv.3 line (cost 2).
    static TARGET: CardDef = CardDef {
        number: "T-TGT",
        name: "マスターティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // A non-[Tyrannomon]/[Dinosaur] hand Digimon (predicate miss) with a valid Red Lv.3 line.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle, so the
    // attacker's survival never depends on whether the digivolution went through.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 60;
        g.players[0].deck = vec!["T-PLN".into(); 4]; // §8-1-3 digivolve draw
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX11-001");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(CARD.form.as_trait() == Form::InTraining.as_trait());
        assert!(test_base_traits(&CARD).any(|t| t == "レッサー型"));
        assert!(test_base_traits(&CARD).any(|t| t == "リベレイター"));
        assert_eq!(CARD.effects.len(), 1, "only the inherited box");
        assert!(matches!(CARD.effects[0].active_at, ActiveAt::Inherited));
        assert!(matches!(CARD.effects[0].when, When::WhenAttacking));
        assert!((CARD.effects[0].uses_per_turn == 1), "[Once Per Turn]");
    }

    // Host carries Koromon → its attack may digivolve into the [Dinosaur] hand card at NORMAL cost.
    #[test]
    fn inherited_attack_digivolves_into_hand() {
        let reg = Registry::new(vec![&CARD, &HOST, &TARGET, &PLAIN, &SEC_TAMER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX11-001", "T-HOST"]));
        g.players[0].hand = vec!["T-TGT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack(),
            ["EX11-001", "T-HOST", "T-TGT"],
            "digivolved into the [Dinosaur] hand card mid-attack"
        );
        assert_eq!(c.memory, 8 - 2, "NORMAL line cost 2 — no reduction printed");
    }

    // Declining the gate → no digivolve ("may"), and no cost is paid.
    #[test]
    fn declined_gate_no_digivolve() {
        let reg = Registry::new(vec![&CARD, &HOST, &TARGET, &PLAIN, &SEC_TAMER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX11-001", "T-HOST"]));
        g.players[0].hand = vec!["T-TGT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["EX11-001".to_string(), "T-HOST".to_string()]),
        );
        assert_eq!(c.players[0].hand, vec!["T-TGT".to_string()]);
        assert_eq!(c.memory, 8);
    }

    // No valid predicate target in hand → the whole clause is skipped, gate included. Revert-proof
    // for the name-OR-trait predicate: a plain Digimon with a valid line raises no question at all
    // (an unscripted pause would fail this test).
    #[test]
    fn no_matching_hand_target_no_offer() {
        let reg = Registry::new(vec![&CARD, &HOST, &TARGET, &PLAIN, &SEC_TAMER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX11-001", "T-HOST"]));
        // Valid Red Lv.3 line, but neither [Tyrannomon]-name nor [Dinosaur].
        g.players[0].hand = vec!["T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-PLN".to_string()]);
        assert_eq!(c.memory, 8);
    }
}
