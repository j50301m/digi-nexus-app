//! BT17-102 Greymon（グレイモン） — Digimon / White / Lv.4 / DP 5000 / play 5 / Champion / Vaccine / [Dinosaur].
//! Digivolve: Red/Blue/Yellow/Green Lv.3: Cost 3.
//! Special Digivolution Condition: [Digivolve] Lv.3 w/[Agumon] in name: Cost 2
//! Effect: [When Digivolving] If this Digimon's name is [Koromon], this Digimon gets +3000 DP for the
//!           turn. Then, delete 1 of your opponent's Digimon with as much or less DP as this Digimon.
//!         [All Turns] This Digimon gains all the names of level 3 or lower cards in its digivolution
//!           cards.
//!         [On Deletion] You may play 1 Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name from
//!           your hand without paying the cost, or hatch in your breeding area.
//! Inherited: [On Deletion] You may play 1 Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name
//!            from your hand without paying the cost, or hatch in your breeding area.
//! Security: (none)
//! Q&A:
//!   Q2901 — a Digimon with the names gained from the `[All Turns]` effect IS considered to be moved
//!     (breeding→battle counts with the gained names).
//!   Q2902 — digivolving into this card counts as digivolving into a card with the gained names too.
//!   Q2903 — the `[All Turns]` names include (Rule) names on the Lv≤3 cards.
//!   Q4713 — the `[When Digivolving]` "then delete" half RUNS even if the name isn't [Koromon] (only
//!     the +3000 DP half is gated on [Koromon]); the delete reads the (possibly +3000) DP.
//!   Q5965 — the `[On Deletion]` lets you CHOOSE between playing a [Tai]/[Kari] Tamer for free OR
//!     hatching, or decline entirely.
//!
//! - effect[1] `[On Deletion]` + inherited `[On Deletion]` (same body): optionally play a [Tai
//!   Kamiya]/[Kari Kamiya] Tamer from hand for free OR hatch (Q5965 — a modal, declinable).
//!
//! References: Q2901-2903

use crate::card_query::catalog::bt17_102 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_102::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_102::MODE_DECLINE;
use crate::decision::prompt::catalog::bt17_102::MODE_HATCH;
use crate::decision::prompt::catalog::bt17_102::MODE_PLAY_TAMER;
use crate::decision::prompt::catalog::bt17_102::ONDEL_GATE;
use crate::decision::prompt::catalog::bt17_102::ONDEL_PLAY_PICK;

/// "a Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name."
fn tai_or_kari(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (query::PRINTED_1.matches(&d) || query::PRINTED_2.matches(&d))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon's name is [Koromon]" — stack-gained names included (the flag folds into
    // `name_matches_is`). +3000 DP for the turn.
    if !ctx.matches_name(&me, &query::NAME_EXACT_KOROMON) {
        return delete_le_own_dp(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: me,
            delta: 3000,
            duration: Duration::ThisTurn,
        }],
        |ctx, _applied| delete_le_own_dp(ctx),
    ))
}

/// "Then, delete 1 of your opponent's Digimon with as much or less DP as this Digimon." (Q4713 —
/// unconditional.) The cap is this Digimon's DP READ on the board the buff left, so a buff that was
/// blocked does not raise it.
fn delete_le_own_dp(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let targets = ctx.all_digimons(Filter::opponent_digimon().max_dp(ctx.dp(&me)));
    let Some(target) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[On Deletion]` (printed top + inherited): optionally play a [Tai]/[Kari] Tamer for free OR hatch.
fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Option A: a [Tai]/[Kari] Tamer in hand.
    let play_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(tai_or_kari))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // Option B: a legal hatch (empty breeding + non-empty egg deck).
    let can_hatch = ctx.game.breeding(p).next().is_none() && ctx.game.egg_deck_len(p) > 0;
    if play_cands.is_empty() && !can_hatch {
        return Ok(Outcome::Nothing); // nothing to do
    }
    // Q5965: a modal choice (or decline). Build the available mode options dynamically.
    // Track which index corresponds to play vs hatch so dispatch is index-based, not string-based.
    let mut mode_labels: Vec<&PromptRef> = Vec::new();
    let mut play_mode_idx: Option<usize> = None;
    let mut hatch_mode_idx: Option<usize> = None;
    if !play_cands.is_empty() {
        play_mode_idx = Some(mode_labels.len());
        mode_labels.push(&MODE_PLAY_TAMER);
    }
    if can_hatch {
        hatch_mode_idx = Some(mode_labels.len());
        mode_labels.push(&MODE_HATCH);
    }
    mode_labels.push(&MODE_DECLINE); // always last
    let choice = ctx.pick_mode_prompt(&mode_labels, &ONDEL_GATE)?;
    if play_mode_idx == Some(choice) {
        let opts: Vec<CardId> = play_cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &ONDEL_PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(index, _)) = play_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    } else if hatch_mode_idx == Some(choice) {
        Ok(Outcome::Sequence(vec![Op::HatchDigiEgg { player: p }]))
    } else {
        Ok(Outcome::Nothing) // "Do nothing" or unrecognised index
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT17-102",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // RedBlueYellowGreen 3 from Lv.3 — a §8-1-2-1 OR colour line = four single-colour lines
        // (`digivolve_line_ok` ANDs `req.colors`, so `&[Red,Blue,Yellow,Green]` would wrongly demand a
        // single source carrying ALL four; BT9-083 convention).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Agumon] in name: Cost 2
        DigivolveReq {
            level: Some(3),
            name: Some("アグモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    gains_low_level_stack_names: Some(TurnScope::Always),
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
                "[When Digivolving] If this Digimon's name is [Koromon], this Digimon gets +3000 DP for the turn. Then, delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【進化時】このデジモンの名称が「コロモン」なら、ターン終了まで、このデジモンをDP+3000。その後、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【進化時】若此數碼寶貝的名稱是「滾球獸」，在回合結束前，此數碼寶貝的DP值+3000。之後，消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【进化时】若此数码宝贝的名称为“滚球兽”，则直到回合结束为止，此数码宝贝的DP+3000。此后，消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name from your hand without paying the cost, or hatch in your breeding area.",
                "【消滅時】自分の手札から、名称に「八神太一」/「八神ヒカリ」を含むテイマーカード1枚をコストを支払わずに登場するか、自分の育成エリアに孵化できる。",
                "【消滅時】從我方手牌中，1張名稱包含「八神太一」/「八神嘉兒」的馴獸師卡不需耗費消耗值即可登場、或可以在我方育成區進行孵化。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张名称中包含“八神太一”/“八神光”的驯兽师卡牌，或可以在我方的养成区中孵化。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 Tamer card with [Tai Kamiya] or [Kari Kamiya] in its name from your hand without paying the cost, or hatch in your breeding area.",
                "【消滅時】自分の手札から、名称に「八神太一」/「八神ヒカリ」を含むテイマーカード1枚をコストを支払わずに登場するか、自分の育成エリアに孵化できる。",
                "【消滅時】從我方手牌中，1張名稱包含「八神太一」/「八神嘉兒」的馴獸師卡不需耗費消耗值即可登場、或可以在我方育成區進行孵化。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张名称中包含“八神太一”/“八神光”的驯兽师卡牌，或可以在我方的养成区中孵化。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::LowLevelStackNames(0)],
            id: "upper-review2",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon gains all the names of level 3 or lower cards in its digivolution cards.",
                "【お互いのターン】このデジモンはこのデジモンの進化元にあるLv.3以下のカードの名称全てを得る。",
                "【雙方回合】此數碼寶貝獲得此數碼寶貝的進化元中Lv.3以下卡片的全部名稱。",
                "【双方的回合】此数码宝贝获得此数码宝贝进化源中所有等级不高于Lv.3的卡牌的名称。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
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
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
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

    // A Lv.3 [Koromon]-named card to bury (so the stack-name flag makes Greymon match [Koromon]).
    // Red so it satisfies BT17-102's "Red/Blue/Yellow/Green Lv.3" digivolve line as a source.
    static KOROMON: CardDef = CardDef {
        number: "T-KORO",
        name: "コロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.3 [Agumon] source (the special-digi line).
    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(8000), // = 5000 + 3000 (after the +3000) → deletable when Koromon
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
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

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g
    }

    #[test]
    fn special_agumon_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("アグモン") && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.gains_low_level_stack_names.is_some(),
            "the stack-name flag is set"
        );
    }

    // [All Turns]: with a Lv.3 [Koromon] buried, the instance's name matches [Koromon] (the flag).
    #[test]
    fn stack_name_flag_makes_greymon_match_koromon() {
        let reg = Registry::new(vec![&CARD, &KOROMON]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-KORO", "BT17-102"]));
        assert!(
            crate::name_matches_is(&g, &reg, 1, "コロモン"),
            "the [All Turns] flag aggregates the Lv.3 [Koromon] stack name"
        );
        assert!(
            crate::name_matches_is(&g, &reg, 1, "グレイモン"),
            "it still matches its own printed name [Greymon]"
        );
    }

    // [When Digivolving]: name is [Koromon] (via the buried Lv.3) → +3000 DP, then delete an opp
    // Digimon with DP ≤ this Digimon's (5000 + 3000 = 8000).
    // The delete cap is this Digimon's DP READ on the board the +3000 left, not the pre-buff DP plus
    // 3000. §2-5 floors effective DP at 0, so under a -9000 debuff the +3000 lands and the DP is
    // still 0 — nothing is deletable. Reverting the two-step split predicts 0 + 3000 = 3000 and
    // deletes a 3000-DP Digimon the effect never reached.
    #[test]
    fn the_delete_cap_is_the_dp_the_buff_really_left() {
        static OPP3: CardDef = CardDef {
            number: "T-OPP3",
            name: "Opp3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KOROMON, &OPP3, &FILL]);
        let mut g = game();
        let mut src = inst(1, &["T-KORO"]);
        src.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-9000),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT17-102".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if !options.is_empty() => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "5000 − 9000 + 3000 floors at 0 DP, so no opponent Digimon is at or under it"
        );
    }

    #[test]
    fn when_digivolving_koromon_buffs_and_deletes() {
        let reg = Registry::new(vec![&CARD, &KOROMON, &AGUMON, &OPP4, &FILL]);
        let mut g = game();
        // Source: a Lv.3 [Koromon] (so after digivolve, [Koromon] is a buried Lv.3 → name matches).
        g.players[0].battle.push(inst(1, &["T-KORO"]));
        g.players[0].hand = vec!["BT17-102".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // 8000 DP = deletable at 8000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon (8000 DP ≤ 8000) was deleted"
        );
    }

    // [On Deletion]: a deleted Greymon may play a [Tai Kamiya] Tamer from hand for free (Q5965 modal).
    // Driven through a real opponent `[Main]` deleter; answer the modal "play the Tamer".
    #[test]
    fn on_deletion_plays_tai_tamer() {
        // An opponent Digimon whose `[Main]` deletes p0's Greymon (iid 1).
        static OPP_DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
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
        let reg = Registry::new(vec![&CARD, &TAI, &OPP_DELETER]);
        let mut g = game();
        g.turn = 1; // opponent's turn → the deleter's [Main] is p1's effect
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["BT17-102"]));
        g.players[0].hand = vec!["T-TAI".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The [On Deletion] modal: pick index 0 = "Play a [Tai]/[Kari] Tamer".
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT17-102"),
            "Greymon went to the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAI")),
            "the [On Deletion] played the [Tai Kamiya] Tamer for free"
        );
    }

    // box2 inherited [On Deletion] (same body): a CARRIER (with this Greymon buried under it) is
    // deleted → the inherited box may still play a [Tai Kamiya] Tamer for free. `ActiveAt::Inherited`
    // boxes are dormant while the card is the top of its own stack (state.rs `for_each_stack_mod`), so
    // the whole carrier — not the bare Greymon — must be what leaves.
    #[test]
    fn inherited_on_deletion_plays_tai_tamer_when_carrier_deleted() {
        static CARRIER: CardDef = CardDef {
            number: "T-CARR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        static OPP_DELETER: CardDef = CardDef {
            number: "T-DEL2",
            name: "Del2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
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
        let reg = Registry::new(vec![&CARD, &CARRIER, &TAI, &OPP_DELETER]);
        let mut g = game();
        g.turn = 1;
        g.memory = -3;
        // Greymon buried under a carrier — the inherited [On Deletion] is live for the carrier.
        g.players[0].battle.push(inst(1, &["BT17-102", "T-CARR"]));
        g.players[0].hand = vec!["T-TAI".into()];
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-CARR"),
            "the carrier (with Greymon buried) was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAI")),
            "the inherited [On Deletion] played the [Tai Kamiya] Tamer for free"
        );
    }
}
