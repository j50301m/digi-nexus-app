//! BT15-039 Bombermon（ボマーモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Mutant], Virus.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Gammamon] in name: Cost 3
//!         [On Play] [When Digivolving] Until the end of your opponent's turn, 1 of their Digimon
//!           gets -3000 DP and gains "[On Deletion] Lose 1 memory."
//!         [All Turns] This Digimon gains all of the effects of cards with [Gammamon] in their names
//!           in this Digimon's digivolution cards.
//! Inherited: [All Turns] This Digimon gains all of the effects of cards with [Gammamon] in their
//!            names in this Digimon's digivolution cards.
//! Security: (none)
//!
//! - digivolve: printed Yellow Lv.4 cost 3 PLUS the special line "[Digivolve] Lv.4 w/[Gammamon] in
//!   name: Cost 3" (`level: 4`, `name: Some("ガンマモン")`, cost 3 — drops the colour requirement).
//!
//! - `[On Play] [When Digivolving]` = two effects sharing one body (you can't both play AND digivolve
//!   in one event, so no double-fire): pick 1 opponent Digimon → -3000 DP until the end of the
//!   opponent's turn AND grant it the GRANTED `[On Deletion] Lose 1 memory` (effect[2]) for the same
//!   duration. Q2520: if the -3000 brings it to 0 and it's deleted, the granted [On Deletion] still
//!   makes the opponent lose 1 memory. Mandatory ("1 of their Digimon") — skipped only if the
//!   opponent has no Digimon.
//!
//! References: Q2521, Q2522, Q2523.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_039::PICK;

fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &PICK)? else {
        return Ok(Outcome::Nothing);
    };
    let expires = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: iid.clone(),
            delta: -3000,
            duration: expires.clone(),
        },
        Op::GrantEffect {
            targets: vec![iid],
            source: CardId::from("BT15-039"),
            effect_idx: 2,
            expires,
        },
    ]))
}

/// effect[2] GRANTED `[On Deletion] Lose 1 memory`: the grant runs with `controller` = the
/// recipient's owner (the opponent), so the opponent loses the memory when their Digimon is deleted.
fn granted_on_deletion_lose_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-039",
    name: "ボマーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::MUTANT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Gammamon] in name: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("ガンマモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    // M1: gains all TOP-box effects of [Gammamon] digivolution cards (top box + inherited box both
    // print this clause; each has its own descriptor).
    effect_acquisitions: &[
        EffectAcquisition {
            turn: TurnScope::Always,
            subset: EffectSubset::Upper,
            active_at: ActiveAt::Top,
            donors: EffectDonors::Names(AbsorbedNames::Contains(&["ガンマモン"])),
        },
        EffectAcquisition {
            turn: TurnScope::Always,
            subset: EffectSubset::Upper,
            active_at: ActiveAt::Inherited,
            donors: EffectDonors::Names(AbsorbedNames::Contains(&["ガンマモン"])),
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until the end of your opponent's turn, 1 of their Digimon gets -3000 DP and gains \"[On Deletion] Lose 1 memory.\"",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-3000し、「【消滅時】メモリー-1。」の効果を与える。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-3000，並造成「【消滅時】記憶體-1。」的效果。",
                "【登场时】【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-3000，并给与其“【消灭时】内存值-1。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Lose 1 memory.",
                "【消滅時】メモリー-1。",
                "【消滅時】記憶體-1。",
                "【消灭时】内存值-1。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Acquisition(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon gains all of the effects of cards with [Gammamon] in their names in this Digimon's digivolution cards.",
                "【お互いのターン】このデジモンは、このデジモンの進化元にある名称に「ガンマモン」を含むカードの効果全てを得る。",
                "【雙方回合】此數碼寶貝獲得此數碼寶貝的進化元中名稱包含「伽馬獸」的卡片的全部效果。",
                "【双方的回合】此数码宝贝获得此数码宝贝进化源中的名称中包含“伽马兽”的卡牌的所有效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                run: |ctx| on_play_or_digivolve(ctx),
                uses_per_turn: 0,
                condition: None,
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                run: |ctx| on_play_or_digivolve(ctx),
                uses_per_turn: 0,
                condition: None,
            },
        ),
        // effect[2]: the GRANTED "[On Deletion] Lose 1 memory" (never fires on Bombermon itself —
        // `ActiveAt::Granted` only fires when installed onto a recipient via `Op::GrantEffect`).
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                run: |ctx| granted_on_deletion_lose_memory(ctx),
                uses_per_turn: 0,
                condition: None,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP7K: CardDef = CardDef {
        number: "T-O7",
        name: "Opp7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Main] card that deletes iid 10 — drives the granted [On Deletion].
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
                uses_per_turn: 0,
                condition: None,
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve a yellow Lv.4 into Bombermon with an opponent Digimon present →
    // pick it → -3000 DP and the granted effect[2] installed on it.
    #[test]
    fn on_digivolve_reduces_dp_and_installs_grant() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &OPP7K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y4"])); // yellow Lv.4 source
        g.players[0].hand = vec!["BT15-039".into()];
        g.players[0].deck = vec!["T-Y4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O7"])); // opp 7000 DP
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 4000, "-3000 from 7000");
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert!(
            foe.installed()
                .iter()
                .any(|i| i.source == "BT15-039" && i.effect_idx == 2),
            "granted [On Deletion] installed on the opponent Digimon"
        );
    }

    // [On Play]: an opponent Digimon present → pick it → -3000 DP and the granted effect[2] installed.
    #[test]
    fn on_play_reduces_dp_and_installs_grant() {
        let reg = Registry::new(vec![&CARD, &OPP7K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-039".into()];
        g.players[1].battle.push(inst(10, &["T-O7"])); // opp 7000 DP
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 4000, "-3000 from 7000");
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert!(
            foe.installed()
                .iter()
                .any(|i| i.source == "BT15-039" && i.effect_idx == 2),
            "granted [On Deletion] installed on the opponent Digimon"
        );
    }

    // effect[2]: a granted opponent Digimon that is deleted makes the OPPONENT lose 1 memory (Q2520).
    #[test]
    fn granted_on_deletion_loses_memory() {
        let reg = Registry::new(vec![&CARD, &OPP7K, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        let mut foe = inst(10, &["T-O7"]);
        foe.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT15-039".into(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(foe);
        g.players[0].battle.push(inst(1, &["T-DEL"]));
        let before = crate::memory_from(&g, 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Digimon deleted"
        );
        assert_eq!(
            crate::memory_from(c, 1) - before,
            -1,
            "the opponent (recipient's owner) lost 1 memory on deletion"
        );
    }

    #[test]
    fn absorbs_gammamon_field_set() {
        assert_eq!(
            CARD.effect_acquisitions[0].donors,
            EffectDonors::Names(AbsorbedNames::Contains(&["ガンマモン"]))
        );
        assert_eq!(CARD.digivolve.len(), 2);
    }
}
