//! BT18-007 Gazimon（ガジモン） — Digimon / Red·Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Mammal].
//! Digivolve: Red/Purple Lv.2: Cost 1.
//! Effect: [Special Digivolution Condition] [Digivolve] [Pagumon]: Cost 0
//!         [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Millenniummon] in its name
//!         and 1 card with the [Composite] or [Wicked God] trait among them to the hand. Return the
//!         rest to the bottom of the deck.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!            battled.)
//! Security: (none)
//! Q&A: Q2909 — if cards that are targets of this effect are revealed, you MUST add as many as
//!      possible (each slot is mandatory when a candidate exists).

use crate::card_query::catalog::bt18_007 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_007::GROUP_MILLENNIUMMON_NAME;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_007::GROUP_COMPOSITE_OR_WICKED_GOD;

use crate::decision::prompt::catalog::bt18_007::ADD_COMPOSITE;
use crate::decision::prompt::catalog::bt18_007::ADD_MILLENNIUMMON;

/// "[Millenniummon] in its name" — any card type.
fn has_millenniummon_name(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_MILLENNIUMMON)
}

/// "the [Composite] or [Wicked God] trait" — any card type.
fn composite_or_wicked_god(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt18_007::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_007::TRAIT_EXACT_2.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the deck top (the last `Vec` element).
            // ONE window: slot 1 a [Millenniummon]-name card, slot 2 a [Composite]/[Wicked God]
            // card — each mandatory when present (Q2909). A Millenniummon-name card could itself carry
            // [Composite]; "two DISTINCT cards" is the window's unconditional cross-role exclusion, and
            // the name slot is pre-filtered so it can't take the trait slot's only candidate (Q2909's
            // "add as many as possible" forces the 2-add maximum).
            let mil_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, has_millenniummon_name);
            let comp_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, composite_or_wicked_god);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_MILLENNIUMMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_MILLENNIUMMON_NAME.clone()),
                            eligible: joint_first_role_cands(&mil_offsets, &comp_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_COMPOSITE.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_COMPOSITE_OR_WICKED_GOD.clone()),
                            eligible: comp_offsets,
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
    number: "BT18-007",
    name: "ガジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // "Red/Purple Lv.2: Cost 1" = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Pagumon]: Cost 0 (exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("パグモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Millenniummon] in its name and 1 card with the [Composite] or [Wicked God] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ミレニアモン」を含むカード1枚と特徴に「合成型」/「邪神型」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「千年獸」的卡片和1張擁有「合成型」/「邪神型」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“千年兽”的卡牌和1张拥有“合成型”/“邪神型”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MILLENNIUMMON: CardDef = CardDef {
        number: "T-MIL",
        name: "ミレニアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::WICKED_GOD], // overlaps slot 2 — proves sequential distinctness
        ..CardDef::EMPTY
    };
    static COMPOSITE_D: CardDef = CardDef {
        number: "T-COMP",
        name: "Compositemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::COMPOSITE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Millenniummon]-NAME card without the [Composite]/[Wicked God] traits — name-slot only.
    static MOON: CardDef = CardDef {
        number: "T-MOON",
        name: "ムーンミレニアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn drive_grouped(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
        r
    }

    // [On Play]: reveal Millenniummon + a separate [Composite] card + a filler → add BOTH the
    // Millenniummon (slot 1) AND the distinct [Composite] card (slot 2); the filler to the deck bottom.
    // The Millenniummon (which ITSELF carries [Composite]) is NOT reused for slot 2 (sequential exclusion).
    #[test]
    fn on_play_adds_millenniummon_and_composite_distinct() {
        let reg = Registry::new(vec![&CARD, &MILLENNIUMMON, &COMPOSITE_D, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-007".into()];
        // offsets 0/1/2 (top→down) = MIL / COMP / FILLER (top = last Vec element).
        g.players[0].deck = vec!["T-F".into(), "T-COMP".into(), "T-MIL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MIL"),
            "Millenniummon added (slot 1)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-COMP"),
            "distinct [Composite] card added (slot 2)"
        );
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-F"),
            "filler to deck bottom"
        );
    }

    // Q2909 joint satisfiability: the reveal holds the overlap card (Millenniummon — a name AND a
    // [Composite]) plus a name-only MoonMillenniummon; slot 2 has NO other candidate. LOAD-BEARING
    // ordering: the overlap card is ON TOP, so the greedy answer takes it for the name slot and
    // starves slot 2 unless the pre-filter removes it from slot 1.
    #[test]
    fn overlap_prefilter_keeps_composite_slot_fillable() {
        let reg = Registry::new(vec![&CARD, &MILLENNIUMMON, &MOON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-007".into()];
        // offsets 0/1/2 (top→down) = MIL (overlap) / MOON (name-only) / FILLER.
        g.players[0].deck = vec!["T-F".into(), "T-MOON".into(), "T-MIL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MOON"),
            "the name-only MoonMillenniummon fills slot 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MIL"),
            "the overlap Millenniummon is kept for (and added by) slot 2"
        );
    }

    // Only a Millenniummon revealed (no separate [Composite] card) → add just the Millenniummon; its
    // own [Composite] trait does NOT let it fill slot 2 too (sequential exclusion).
    #[test]
    fn on_play_adds_only_millenniummon_when_no_other_composite() {
        let reg = Registry::new(vec![&CARD, &MILLENNIUMMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-007".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-MIL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MIL"),
            "the lone Millenniummon added"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-F").count(),
            2,
            "both fillers to bottom"
        );
    }

    // Inherited ＜Retaliation＞ granted to the carrier while Gazimon is a digivolution card (buried
    // under a top Digimon — stack is [bottom … top], so Gazimon sits below the active top).
    #[test]
    fn inherited_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &COMPOSITE_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-007", "T-COMP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
