//! BT20-083 Omekamon（オメカモン） — Digimon / White / Lv.4 / DP 5000 / play cost 5 / Champion / Data /
//!   [Puppet]·[X Antibody]·[LIBERATOR].
//! Digivolve: (none printed)
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] If you have 1 or fewer security cards, this Digimon may digivolve into [Omnimon (X
//!     Antibody)] in the hand, ignoring digivolution requirements and without paying the cost.
//!   [On Deletion] You may place this card as the bottom digivolution card of your [King Drasil_7D6]
//!     in the breeding area.
//!   (Rule) Name: Also treated as [X Antibody].
//! [Inherited]
//!   [Breeding] [Opponent's Turn] When your security stack is removed from, by suspending this Digimon,
//!     play 1 [Omekamon] from this Digimon's digivolution cards without paying the cost.
//! [Security] (none)
//! Q&A:
//!   Q4409 — a [Breeding] effect triggers/activates only while its card is in the breeding area.
//!   Q4410 — on a simultaneous security check, [Security] effects take precedence; otherwise the turn
//!     player activates first.
//!   Q4411 — you CAN suspend the breeding Digimon (with Omekamon in its dvc) and play THAT Omekamon
//!     itself from the digivolution cards (the inherited effect's source is the Omekamon under-card).
//!
//! References: §15-7, §15-7-5, §2-3-11-4, §3-4-7-8, §4-15, §4-4-2, §8-1-2-7.

use crate::card_query::catalog::bt20_083 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_083::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt20_083::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt20_083::PLACE_UNDER_KING_GATE;
use crate::decision::prompt::catalog::bt20_083::PLAY_OMEKA_GATE;
use crate::decision::prompt::catalog::bt20_083::PLAY_OMEKA_PICK;

/// `[On Play]`: if ≤1 security, THIS Omekamon may digivolve into [Omnimon (X Antibody)] in hand,
/// ignoring requirements and cost.
fn on_play(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "If you have 1 or fewer security cards."
    if ctx.game.security_len(p) > 1 {
        return Ok(Outcome::Nothing);
    }
    // The [Omnimon (X Antibody)]-named Digimon cards in hand (alias-aware name-contains).
    let hand_targets = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt20_083::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_OMNIMON_X_ANTIBODY.matches(&d),
    );
    if hand_targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_targets
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_targets.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt20_083::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[On Deletion]`: you MAY place THIS card (now in the trash, §4-15) as the BOTTOM digivolution
/// card (§4-4-2) of your [King Drasil_7D6] in the breeding area. Live :
/// `place_trash_cards_under` resolves its host via `find_field_instance`, so a breeding host is
/// reachable; §8-1-2-7 a placement is not a digivolution (no `[When Digivolving]`); §3-4-7-8
/// permits targeting the breeding card because the text explicitly references the breeding area.
fn on_deletion_place_under_king(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "your [King Drasil_7D6] in the breeding area" — the breeding instance whose ACTIVE TOP is
    // exactly that name (bare bracket §2-3-1-2, alias-aware; a digivolved breeding Digimon is no
    // longer named [King Drasil_7D6]).
    let Some(host) = ctx
        .game
        .breeding(p)
        .find(|i| {
            field_top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_EXACT_2))
        })
        .map(|i| i.iid())
    else {
        return Ok(Outcome::Nothing);
    };
    // Use the original source; another same-number copy cannot replace it.
    let Some(trash_index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&PLACE_UNDER_KING_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Choose,
        player: p,
        host,
        indices: vec![trash_index],
        below_top: false, // "as the bottom digivolution card" (§4-4-2)
    }]))
}

/// inherited `[Breeding][Opponent's Turn]` `When::WhenSecurityRemoved`: on YOUR security removal during
/// the opponent's turn, by suspending THIS breeding carrier, play 1 [Omekamon] from its dvc free.
const BREEDING_PLAY_OMEKAMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
            return false;
        };
        // "[Opponent's Turn]" + "your security stack is removed from."
        if ctx.game.turn() == ctx.controller || !players.contains(&ctx.controller) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // The carrier must be a BREEDING-area instance (Q4409 — a [Breeding] effect only acts in breeding).
        let Some((p, ix, in_breeding)) = find_breeding_or_battle(ctx, me.clone()) else {
            return false;
        };
        if !in_breeding {
            return false;
        }
        // The benefit's [Omekamon] under-card is read in the continuation (§15-7-5). It is always
        // there anyway: an `ActiveAt::Breeding` box is live only while its own card is a digivolution
        // card, and that card is this [Omekamon].
        // §15-7-4 cost = suspend THIS breeding carrier: unavailable if already suspended / restricted.
        if ctx.game.breeding(p).nth(ix).is_none_or(|i| i.suspended())
            || ctx.restricted(&me, Restriction::Suspend)
        {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_OMEKA_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-8-3-7: the under-card slot is read on the post-cost board.
            let Some(selected) = ctx.for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_cards_where_prompt(&me, is_omekamon, 1, 1, &PLAY_OMEKA_PICK)
                    .map(|cards| cards.first().cloned()),
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
                card: selected,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }]))
        }),
    }),
};

/// The card this Digimon's own inherited box plays back: a Digimon card named [Omekamon].
fn is_omekamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_3.matches(&d)
}

/// Locate `iid` in the controller's breeding OR battle area, reporting whether it is in BREEDING.
/// Returns `(player, index_in_that_zone, in_breeding)`. Breeding is checked first (the inherited
/// `[Breeding]` carrier sits there). `None` if not found.
fn find_breeding_or_battle(ctx: &Ctx, iid: Iid) -> Option<(Pid, usize, bool)> {
    for p in 0..2usize {
        if let Some(ix) = ctx.game.breeding(p).position(|i| i.iid() == iid) {
            return Some((p, ix, true));
        }
        if let Some(ix) = ctx.game.battle(p).position(|i| i.iid() == iid) {
            return Some((p, ix, false));
        }
    }
    None
}

pub static CARD: CardDef = CardDef {
    number: "BT20-083",
    name: "オメカモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::LIBERATOR,
    ],
    also_named: &["X抗体"],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] If you have 1 or fewer security cards, this Digimon may digivolve into [Omnimon (X Antibody)] in the hand, ignoring digivolution requirements and without paying the cost.",
                "【登場時】自分のセキュリティが1枚以下なら、このデジモンを手札の「オメガモンX抗体」に進化条件を無視してコストを支払わずに進化できる。",
                "【登場時】若自己安全區的卡片在1張以下，此數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中的「奧米加獸X抗體」。",
                "【登场时】若我方持有的安防卡牌不多于1张，则可以将此数码宝贝无视进化条件且不支付费用进化成手牌中的“奥米加兽X抗体”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may place this card as the bottom digivolution card of your [King Drasil_7D6] in the breeding area.",
                "【消滅時】このカードを育成エリアの自分の「イグドラシル_7D6」の進化元の下に置ける。",
                "【消滅時】可將這張卡片放置在我方育成區「世界樹＿7D6」的進化元下面。",
                "【消灭时】可以将此卡牌置于我方养成区中的“世界树_7D6”进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Breeding] [Opponent's Turn]",
                "[育成]【相手のターン】",
                "［育成］【對方回合】",
                "[养成]【对方的回合】",
            )),
            text: PromptText::new(
                "[Breeding] [Opponent's Turn] When your security stack is removed from, by suspending this Digimon, play 1 [Omekamon] from this Digimon's digivolution cards without paying the cost.",
                "[育成]【相手のターン】自分のセキュリティが減ったとき、このデジモンをレストさせることで、このデジモンの進化元から、「オメカモン」1枚をコストを支払わずに登場させる。",
                "［育成］【對方回合】我方安全區卡片減少時，使此數碼寶貝休息，從此數碼寶貝的進化元中，1張「奧米卡獸」不需耗費消耗值即可登場。",
                "[养成]【对方的回合】当我方的安防卡牌减少时，可将此数码宝贝转换为休息状态，并从此数码宝贝的进化源中，不支付费用登场1张“奥米卡兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_place_under_king(ctx),
            },
        ),
        Effect::staged(
            When::WhenSecurityRemoved,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Breeding,
                uses_per_turn: 0,
                condition: None,
                stages: &BREEDING_PLAY_OMEKAMON_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OMNIMON_X: CardDef = CardDef {
        number: "T-OMNIX",
        name: "オメガモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Whitemon",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        level: CardNumber::new(2),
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn blocker_x_antibody_alias() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody canonical hyphen trait"
        );
        assert!(
            crate::test_name_is(&CARD, "X抗体"),
            "(Rule) also treated as [X Antibody]"
        );
        assert!(
            crate::test_name_is(&CARD, "オメカモン"),
            "still its own name"
        );
    }

    // [On Play] with ≤1 security: this Omekamon digivolves into Omnimon (X Antibody) in hand, ignoring
    // requirements and cost. REVERT-PROOF: with 2 security the digivolve isn't offered.
    #[test]
    fn on_play_digivolves_into_omnimon_x_when_low_security() {
        let reg = Registry::new(vec![&CARD, &OMNIMON_X, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-083".into(), "T-OMNIX".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw on the digivolve
        g.players[0].security = vec!["T-FILL".into()]; // exactly 1 → ≤1 satisfied
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OMNIX")
                    && i.stack().contains(&"BT20-083".to_string())),
            "Omekamon digivolved into Omnimon (X Antibody) (Omekamon now its dvc)"
        );
    }

    // [On Play] with 2 security: the digivolve gate is NOT offered (the ≤1 condition fails).
    #[test]
    fn on_play_no_digivolve_with_two_security() {
        let reg = Registry::new(vec![&CARD, &OMNIMON_X, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-083".into(), "T-OMNIX".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()]; // 2 → condition fails
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut offered = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                offered = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !offered,
            "the digivolve gate is not offered with 2 security"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-083")),
            "Omekamon stayed Omekamon (no digivolve)"
        );
    }

    // inherited [Breeding][Opponent's Turn]: on the opponent's turn, when YOUR security is removed, by
    // suspending the breeding carrier, play the [Omekamon] from its digivolution cards for free.
    // Live : `Sim::suspend` reaches a BREEDING carrier via `find_field_instance`
    // (Q4411 confirms the breeding carrier IS the §15-7 "suspend this Digimon" cost). REVERT-PROOF:
    // with the M7 breeding-suspend branch removed, the carrier never rotates and the suspend assert
    // fails.
    #[test]
    fn breeding_plays_omekamon_on_opp_security_removal() {
        // A p1 [Main] Digimon that trashes p0's top security (a removal from p0's stack on p1's turn).
        static SEC_TRASHER: CardDef = CardDef {
            number: "T-STR",
            name: "SecTrasher",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EGG, &SEC_TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // OPPONENT's (p1) turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // toward p1 (the turn player) — no turn flip mid-action
        g.next_iid = 30;
        // p0 breeding carrier: an egg (top) with an Omekamon as its bottom digivolution card.
        g.players[0]
            .breeding
            .push(inst(1, &["BT20-083", "T-EGG"], false));
        g.players[0].security = vec!["T-FILL".into()]; // a card to remove
        g.players[1].battle.push(inst(2, &["T-STR"], false)); // the p1 effect that removes p0's security
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the suspend + play
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The Omekamon was played to the battle area (left the breeding carrier's dvc).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-083")),
            "the [Omekamon] under-card was played from the breeding carrier"
        );
        // The carrier suspended as the cost.
        assert!(
            c.players[0]
                .breeding
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.suspended)
                .unwrap_or(false),
            "the breeding carrier suspended (the §15-7 cost)"
        );
    }

    // The test-only [King Drasil_7D6] breeding host (the BT13-112 idiom: the real host is BT13-007,
    // outside this file's minimal registry — same exact printed name).
    static KING: CardDef = CardDef {
        number: "T-KING",
        name: "イグドラシル_7D6",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A p1 [Main] Digimon that deletes the p0 Omekamon (iid 1) — the [On Deletion] driver.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [On Deletion]: the deleted Omekamon (now in the trash) is placed as the BOTTOM digivolution
    // card of the breeding [King Drasil_7D6]. REVERT-PROOF: the pre-M7 no-op leaves the card in the
    // trash and the breeding stack unchanged — both asserts fail.
    #[test]
    fn on_deletion_places_self_under_breeding_king_drasil() {
        let reg = Registry::new(vec![&CARD, &KING, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // toward p1 (the turn player) — no turn flip mid-action
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-083"], false));
        g.players[0].breeding.push(inst(5, &["T-KING"], false));
        g.players[1].battle.push(inst(2, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the placement
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let king = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 5)
            .expect("king");
        assert_eq!(
            king.stack(),
            vec!["BT20-083".to_string(), "T-KING".to_string()],
            "the deleted Omekamon became the breeding King Drasil's BOTTOM digivolution card"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT20-083"),
            "the Omekamon left the trash (placed under the breeding host)"
        );
    }

    // [On Deletion] with no breeding [King Drasil_7D6]: the gate is never offered and the deleted
    // card simply stays in the trash.
    #[test]
    fn on_deletion_without_breeding_king_drasil_stays_in_trash() {
        let reg = Registry::new(vec![&CARD, &EGG, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // toward p1 (the turn player) — no turn flip mid-action
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-083"], false));
        g.players[0].breeding.push(inst(5, &["T-EGG"], false)); // not [King Drasil_7D6]
        g.players[1].battle.push(inst(2, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        let mut offered = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                offered = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !offered,
            "no placement gate without a breeding [King Drasil_7D6]"
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT20-083"),
            "the deleted Omekamon stayed in the trash"
        );
        assert_eq!(
            c.players[0].breeding.first().map(|i| i.stack().to_vec()),
            Some(vec!["T-EGG".to_string()]),
            "the breeding stack is untouched"
        );
    }

    // A SECOND [Omekamon] printing — so a test can tell which one was played.
    static OMEKA2: CardDef = CardDef {
        number: "T-OMEKA2",
        name: "オメカモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO [Omekamon] digivolution cards under the breeding carrier, WHICH
    // one is played is the player's choice. Slot 0 is a non-qualifying filler, so the second
    // candidate is the THIRD slot — an answer read as a slot index would play the wrong card.
    #[test]
    fn the_player_chooses_which_omekamon_the_breeding_box_plays() {
        static SEC_TRASHER: CardDef = CardDef {
            number: "T-STR",
            name: "SecTrasher",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EGG, &OMEKA2, &SEC_TRASHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0]
            .breeding
            .push(inst(1, &["T-FILL", "BT20-083", "T-OMEKA2", "T-EGG"], false));
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(2, &["T-STR"], false));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    candidates = options.clone();
                    e.answer_choice(Answer::Indices(vec![1])) // the SECOND [Omekamon]
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            candidates,
            vec!["BT20-083".to_string(), "T-OMEKA2".to_string()],
            "both [Omekamon] digivolution cards were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OMEKA2")),
            "the [Omekamon] the player chose is the one that was played"
        );
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack().contains(&"BT20-083".to_string())),
            "the candidate the player did NOT choose stayed under the carrier"
        );
    }
}
