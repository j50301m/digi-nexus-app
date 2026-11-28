//! BT20-012 Ginryumon（ギンリュウモン） — Digimon / Red/Black / Lv.4 / DP 6000 / play cost 5 / Champion / Vaccine /
//!   [Beast Dragon]·[X Antibody]·[Chronicle].
//! Digivolve: Red Lv.3: Cost 3 · Black Lv.3: Cost 3.
//! [Effect] [Special Digivolution Condition] [Digivolve] [Ryudamon] or Lv.3 w/[Chronicle] trait: Cost 2
//!   [When Attacking] This Digimon may digivolve into [Hisyaryumon] or a Digimon card with the
//!     [Chronicle] trait in the hand.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::bt20_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_012::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt20_012::DIGIVOLVE_PICK;

/// "into [Hisyaryumon] OR a [Chronicle]-trait Digimon" — the [When Attacking] hand target predicate.
fn hisyaryumon_or_chronicle(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt20_012::TRAIT_EXACT_1.matches(&d))
}

// [When Attacking] this Digimon MAY digivolve into [Hisyaryumon] / a [Chronicle] Digimon in the hand.
fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Hand targets that match the predicate AND whose printed line accepts Ginryumon's top.
    let valid_targets: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 0 },
        hisyaryumon_or_chronicle,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if valid_targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = valid_targets
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = valid_targets.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::bt20_012::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-012",
    name: "ギンリュウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Red, Black]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Ryudamon]: Cost 2 (bare-name §2-3-1 line).
        DigivolveReq {
            name_exact: Some("リュウダモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Chronicle] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["クロニクル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::CHRONICLE,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] This Digimon may digivolve into [Hisyaryumon] or a Digimon card with the [Chronicle] trait in the hand.",
            "【アタック時】このデジモンを手札の「ヒシャリュウモン」か特徴に「クロニクル」を持つデジモンカードに進化できる。",
            "【攻擊時】此數碼寶貝可以進化成手牌中的「飛車龍獸」或擁有「編年史」特徵的數碼寶貝卡。",
            "【攻击时】可以将此数码宝贝进化成手牌中的“飞车龙兽”或拥有“Chronicle”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Ryudamon] Lv.3 base to digivolve INTO Ginryumon (the special name line).
    static RYU: CardDef = CardDef {
        number: "T-RYU",
        name: "リュウダモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Hisyaryumon] Ultimate hand target whose red Lv.4 line accepts Ginryumon (cost 4).
    static HISYA: CardDef = CardDef {
        number: "T-HIS",
        name: "ヒシャリュウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::CHRONICLE],
        ..CardDef::EMPTY
    };
    // An opponent to attack into (so the attack actually declares).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &RYU, &HISYA, &OPP])
    }

    // The special [Ryudamon] line digivolves into Ginryumon for cost 2.
    #[test]
    fn special_ryudamon_line_is_cost_two() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RYU"], false));
        g.players[0].hand = vec!["BT20-012".into()];
        g.players[0].deck = vec!["T-RYU".into(); 2]; // §8-1-3 draw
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
                // T-RYU is red Lv.3 → matches the red-cost-3 line AND the [Ryudamon]-name cost-2 line;
                // pick the cheaper line (cost 2) — its index after dedup-sort is the cheapest = 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("BT20-012")
        );
        assert_eq!(c.memory, 10 - 2, "the [Ryudamon] special line paid cost 2");
    }

    // [When Attacking]: Ginryumon may digivolve into a [Hisyaryumon]/[Chronicle] hand Digimon (cost paid).
    #[test]
    fn when_attacking_digivolves_into_hisyaryumon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        // Ginryumon (unsuspended) on a Lv.3 base, with an opponent Digimon to attack.
        g.players[0]
            .battle
            .push(inst(1, &["T-RYU", "BT20-012"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[0].hand = vec!["T-HIS".into()];
        g.players[0].deck = vec!["T-RYU".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Ginryumon instance");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-HIS"),
            "Ginryumon digivolved into Hisyaryumon when attacking"
        );
    }

    // Inherited [Your Turn] +2000 DP.
    #[test]
    fn inherited_grants_2000_on_your_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-012", "T-HIS"], false));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            9000 + 2000,
            "+2000 on your turn"
        );
    }
}
