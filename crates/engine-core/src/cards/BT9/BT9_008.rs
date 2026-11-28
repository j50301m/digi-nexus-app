//! BT9-008 Agumon (X Antibody)（アグモンX抗体） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie,
//! [Dinosaur]/[X Antibody], Vaccine.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Agumon]
//!         [On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Greymon]
//!           or [Omnimon] in its name and 1 [X Antibody] among them to your hand. Place the rest at
//!           the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1797, Q1798, Q1841, §2-3-1-2, §2-3-1-3.

use crate::card_query::catalog::bt9_008 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_008::GROUP_GREYMON_OMNIMON_NAME;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_008::GROUP_X_ANTIBODY;

use crate::decision::prompt::catalog::bt9_008::NAME_PICK;
use crate::decision::prompt::catalog::bt9_008::XAB_PICK;

fn reveal_add_two(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [Greymon]/[Omnimon]-name add (CONTAINS) and the [X Antibody] add
            // (§2-3-1-2 EXACT name, Q1841 — the trait does not count) are roles over the same reveal —
            // "two distinct cards" is the window's unconditional cross-role exclusion. The name role is
            // pre-filtered so it can't take the [X Antibody] role's only candidate; Q1798's "add as many
            // as possible" forces the 2-add maximum. No PRINTED card sits in both sets under the exact
            // read (a card named [X Antibody] cannot also contain [Greymon]/[Omnimon]), but a future
            // `(Rule) Name: Also treated as [X Antibody]` printing could — the pre-filter stays.
            let name_offsets = offsets_where(&|d| {
                d.matches_name(&query::NAME_CONTAINS_GREYMON)
                    || d.matches_name(&query::NAME_CONTAINS_OMNIMON)
            });
            let xab_offsets = offsets_where(&|d| d.matches_name(&query::NAME_EXACT_X_ANTIBODY));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: NAME_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GREYMON_OMNIMON_NAME.clone()),
                            eligible: joint_first_role_cands(&name_offsets, &xab_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: XAB_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_X_ANTIBODY.clone()),
                            eligible: xab_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-008",
    name: "アグモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("アグモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Greymon] or [Omnimon] in its name and 1 [X Antibody] among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の名称に「グレイモン」か「オメガモン」を含むカードと「X抗体」1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中名稱包含「暴龍獸」或「奧米加獸」的卡片和「X抗體」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“暴龙兽”或“奥米加兽”的卡牌和1张“X抗体”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_two(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_two(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    /// The card the bare bracket actually names (BT9-109's shape): NAMED "X Antibody", carrying no
    /// [X-Antibody] trait, so only the NAME can satisfy the [X Antibody] role.
    static XAB: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    /// Its mirror: the [X-Antibody] TRAIT under a name that is not [X Antibody] — Q1841 says this is
    /// NOT a candidate. Named so it does not contain [Greymon]/[Omnimon] either, so a card added
    /// from this reveal can only be here through the (wrong) trait read.
    static XTRAIT: CardDef = CardDef {
        number: "T-XT",
        name: "Xabmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] from an [Agumon] (special line, cost 0): reveal 3 = Greymon, XAB, filler →
    // add BOTH (Q1798), filler to the deck bottom.
    #[test]
    fn digivolves_from_agumon_and_adds_both_distinct() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &GREYMON, &XAB, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-AGU"]));
        g.players[0].hand = vec!["BT9-008".into()];
        // tail = top: revealed top 3 are GREYMON(o0), XAB(o1), FILLER(o2). +1 for §8-1-3 draw fodder.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-XAB".into(),
            "T-GREY".into(),
            "T-AGU".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string()),
            "Greymon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XAB".to_string()),
            "X Antibody added"
        );
        // Agumon digivolved into Agumon X for cost 0.
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT9-008")
        );
    }

    // effect[0] [On Play]: a direct hand play (not a digivolve) fires the same reveal-add-two body.
    #[test]
    fn on_play_direct_reveals_and_adds_both_distinct() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &XAB, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT9-008".into()];
        // tail = top: revealed top 3 are GREYMON(o0), XAB(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-XAB".into(), "T-GREY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string()),
            "Greymon added via [On Play]"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XAB".to_string()),
            "X Antibody added via [On Play]"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-008")),
            "Agumon (X Antibody) is on the field"
        );
    }

    // Q1797: only the name group has a candidate → add just that one; nothing else changes.
    #[test]
    fn adds_only_available_group() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &GREYMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-AGU"]));
        g.players[0].hand = vec!["BT9-008".into()];
        // revealed: GREYMON(o0), FILLER(o1), FILLER(o2); no [X Antibody].
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-GREY".into(),
            "T-AGU".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string()),
            "name card added"
        );
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-FILL").count(),
            0,
            "no filler in hand"
        );
    }

    /// SYNTHETIC (no printed card has this shape today): a Digimon with [Greymon] in its name whose
    /// `(Rule) Name: Also treated as [X Antibody]` line (§2-3-4-3, the BT20-083/EX11-053 Omekamon
    /// shape) also puts it in the exact-name group. Under the §2-3-1-2 read this is the ONLY way a
    /// single card can sit in both sets, and the Q1798 pre-filter has to survive it.
    static GREYX: CardDef = CardDef {
        number: "T-GX",
        name: "グレイモン Prototype",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DINOSAUR],
        also_named: &["X抗体"],
        ..CardDef::EMPTY
    };

    /// The [X Antibody] role reads the NAME (§2-3-1-2), not the [X-Antibody] TRAIT
    /// (Q1841). The reveal holds a name-only [Greymon] and a TRAIT-only X card: exactly ONE card may
    /// be added. Under the old trait read both roles fill and `T-XT` lands in hand — the engine-level
    /// assertions below (hand contents) come first so a revert fails on behaviour, not on wording.
    #[test]
    fn x_antibody_role_reads_the_name_not_the_trait() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &XTRAIT, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT9-008".into()];
        // tail = top: revealed top 3 are GREYMON(o0), XTRAIT(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-XT".into(), "T-GREY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XT".to_string()),
            "the [X-Antibody] TRAIT alone is not a card named [X Antibody] (Q1841)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string()),
            "the name role still fills — the window ran"
        );
    }

    // Q1798 joint satisfiability: the reveal holds an overlap card (in BOTH sets) and a name-only
    // Greymon; the [X Antibody] role has NO other candidate. LOAD-BEARING ordering: the overlap card
    // is ON TOP, so the greedy answer takes it for the name role and starves the [X Antibody] role
    // unless the pre-filter removes it from the name role.
    #[test]
    fn overlap_prefilter_keeps_xab_role_fillable() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &GREYX, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT9-008".into()];
        // tail = top: revealed top 3 are GREYX(o0, overlap), GREYMON(o1, name-only), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-GREY".into(), "T-GX".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string()),
            "the name-only Greymon fills the name role"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GX".to_string()),
            "the overlap card is kept for (and added by) the [X Antibody] role"
        );
    }
}
