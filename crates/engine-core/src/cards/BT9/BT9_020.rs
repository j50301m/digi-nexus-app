//! BT9-020 Gabumon (X Antibody)（ガブモンX抗体） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie,
//! [Beast]/[X Antibody], Data.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Gabumon]
//!         [On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with
//!           [Garurumon] or [Omnimon] in its name and 1 [X Antibody] among them to your hand. Place
//!           the rest at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1797, Q1798, Q1821, Q1822, Q1841, §2-3-1-2.

use crate::card_query::catalog::bt9_020 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_020::GROUP_GARURUMON_OR_OMNIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_020::GROUP_X_ANTIBODY;

use crate::decision::prompt::catalog::bt9_020::REVEAL_NAME_PROMPT;
use crate::decision::prompt::catalog::bt9_020::REVEAL_X_PROMPT;

/// "[Garurumon] or [Omnimon] in its name" — §2-3-1-3 contains (alias-aware).
fn garurumon_or_omnimon(r: &RevealedCard) -> bool {
    // Through the revealed-card reader: BT15-060 answers to [Omnimon] while it is revealed (Q2543).
    r.matches_name(&query::NAME_CONTAINS_GARURUMON) || r.matches_name(&query::NAME_CONTAINS_OMNIMON)
}

/// "1 [X Antibody]" — a card whose NAME is exactly [X Antibody] (§2-3-1-2 bare bracket, alias-aware
/// via `name_is`; Q1841 on the sibling BT9-046: a card with [X Antibody] in its TRAITS does not
/// count). The card this actually names is the BT9-109 Option, plus every `(Rule) Name: Also treated
/// as [X Antibody]` printing (EX5-070 / BT20-083 / EX11-053).
fn x_antibody(r: &RevealedCard) -> bool {
    r.matches_name(&query::NAME_EXACT_X_ANTIBODY)
}

fn reveal_add_two(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let looked = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                looked
                    .iter()
                    .filter(|r| pred(r))
                    .map(|r| r.offset)
                    .collect()
            };
            // ONE window: the [Garurumon]/[Omnimon]-name add and the [X Antibody] add (Q1797:
            // independent; Q1798: must add if present) are roles over the same reveal — "two distinct
            // cards" is the window's unconditional cross-role exclusion. The name role is pre-filtered
            // so it can't take the [X Antibody] role's only candidate — Garurumon (X Antibody) etc. sit
            // in BOTH sets, and Q1798's "add as many as possible" forces the 2-add maximum.
            let name_offsets = offsets_where(&garurumon_or_omnimon);
            let x_offsets = offsets_where(&x_antibody);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &looked,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_NAME_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GARURUMON_OR_OMNIMON.clone()),
                            eligible: joint_first_role_cands(&name_offsets, &x_offsets),
                            min: 1, // Q1798: add as many as possible
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_X_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_X_ANTIBODY.clone()),
                            eligible: x_offsets,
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
    number: "BT9-020",
    name: "ガブモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Gabumon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("ガブモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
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
            "[On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Garurumon] or [Omnimon] in its name and 1 [X Antibody] among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の名称に「ガルルモン」か「オメガモン」を含むカードと「X抗体」1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中名稱包含「加魯魯獸」或「奧米加獸」的卡片和「X抗體」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“加鲁鲁兽”或“奥米加兽”的卡牌和1张“X抗体”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static GARURU: CardDef = CardDef {
        number: "T-GAR",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    /// The card the bare bracket names (BT9-109's shape): NAMED "X Antibody", carrying no
    /// [X-Antibody] trait, so only the NAME can satisfy the role.
    static XCARD: CardDef = CardDef {
        number: "T-X",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };
    /// Its mirror: the [X-Antibody] TRAIT under a name that is neither [X Antibody] nor
    /// [Garurumon]/[Omnimon] — Q1841 says this is NOT a candidate for either role.
    static XTRAIT: CardDef = CardDef {
        number: "T-XT",
        name: "Xmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GABUMON: CardDef = CardDef {
        number: "T-GAB",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    /// SYNTHETIC (no printed card has this shape today): a [Garurumon]-name Digimon whose
    /// `(Rule) Name: Also treated as [X Antibody]` line (§2-3-4-3, the Omekamon shape) also puts it
    /// in the exact-name group — the only way one card can sit in both sets under the §2-3-1-2 read,
    /// and what the Q1798 pre-filter has to survive.
    static GARUX: CardDef = CardDef {
        number: "T-GARX",
        name: "ガルルモン Prototype",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BEAST],
        also_named: &["X抗体"],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 = Garurumon + X-trait + filler → add both, filler to deck bottom.
    #[test]
    fn on_play_adds_name_and_x_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &GARURU, &XCARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT9-020".into()];
        // tail = top: GARURU(o0), XCARD(o1), FILLER(o2).
        g.players[0].deck = vec!["T-F".into(), "T-X".into(), "T-GAR".into()];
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
                // ONE window: greedy answers each role from its OWN eligible offsets, skipping
                // what an earlier role took.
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
                .any(|card| card.number() == &"T-GAR".to_string()),
            "Garurumon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-X".to_string()),
            "[X Antibody] card added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-F".to_string()),
            "filler to deck bottom"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-F".to_string()),
            "filler not in hand"
        );
    }

    /// The [X Antibody] role reads the NAME (§2-3-1-2), not the [X-Antibody] TRAIT
    /// (Q1841). The reveal holds a name-only [Garurumon] and a TRAIT-only X card: exactly ONE card
    /// may be added. Under the old trait read both roles fill and `T-XT` lands in hand — the
    /// engine-level hand assertions come first, so a revert fails on behaviour.
    #[test]
    fn x_antibody_role_reads_the_name_not_the_trait() {
        let reg = Registry::new(vec![&CARD, &GARURU, &XTRAIT, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT9-020".into()];
        // tail = top: GARURU(o0), XTRAIT(o1), FILLER(o2).
        g.players[0].deck = vec!["T-F".into(), "T-XT".into(), "T-GAR".into()];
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
                .any(|card| card.number() == &"T-GAR".to_string()),
            "the name role still fills — the window ran"
        );
    }

    // Q1798 joint satisfiability: the reveal holds an overlap card (in BOTH sets) and a name-only
    // Garurumon; the [X Antibody] role has NO other candidate.
    // LOAD-BEARING ordering: the overlap card is ON TOP, so the greedy answer takes it for the
    // name role and starves the [X Antibody] role unless the pre-filter removes it.
    #[test]
    fn overlap_prefilter_keeps_xab_role_fillable() {
        let reg = Registry::new(vec![&CARD, &GARURU, &GARUX, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT9-020".into()];
        // tail = top: revealed top 3 are GARUX(o0, overlap), GARURU(o1, name-only), FILLER(o2).
        g.players[0].deck = vec!["T-F".into(), "T-GAR".into(), "T-GARX".into()];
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
                .any(|card| card.number() == &"T-GAR".to_string()),
            "the name-only Garurumon fills the name role"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GARX".to_string()),
            "the overlap card is kept for (and added by) the [X Antibody] role"
        );
    }

    // Q1797: only an [X Antibody] card present (no [Garurumon]/[Omnimon]) — still add the X card.
    #[test]
    fn adds_only_x_when_no_name_match() {
        let reg = Registry::new(vec![&CARD, &XCARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT9-020".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-X".into()];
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
                // ONE window: the name role is empty (answers empty), the X role takes T-X.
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
                .any(|card| card.number() == &"T-X".to_string()),
            "X card added"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-F").count(),
            2,
            "2 fillers to bottom"
        );
    }

    // X-evo: a [Gabumon] may digivolve into this for cost 0 via the named line.
    #[test]
    fn x_evo_from_gabumon() {
        let reg = Registry::new(vec![&CARD, &GABUMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-GAB"]));
        g.players[0].hand = vec!["BT9-020".into()];
        // deck: §8-1-3 bonus draw + reveal-3 fodder.
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-F".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        if r == StepResult::AwaitDecision {
            let d = e.decision().expect("original requirement choice");
            assert_eq!(d.prompt.intent, PickIntent::DigivolveCost);
            assert!(matches!(&d.kind, DecisionKind::ChooseMode { labels, .. }
                if labels.len() == 2 && labels[1].en.contains("Gabumon")));
            r = resume_with_reveal_order(&mut e, Answer::Number(1));
        }
        assert_eq!(r, StepResult::Idle);
        let inst = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap();
        assert_eq!(inst.stack_top().map(String::as_str), Some("BT9-020"));
    }
}
