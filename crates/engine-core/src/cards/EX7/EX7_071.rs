//! EX7-071 Hurricane Screw Shot（ハリケーンビスショット） — Purple Option, play cost 6, [Three Musketeers].
//! [Effect]
//!   When effects trash this card from digivolution cards, gain 1 memory.
//!   While you have a [Three Musketeers] trait Digimon, you may ignore this card's color requirements.
//!   [Main] Delete 1 of your opponent's level 3, 1 of their level 4, and 1 of their level 5 Digimon.
//!     Then, place this card as the bottom digivolution card of 1 of your [Three Musketeers] trait
//!     Digimon.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Delete 1 of your opponent's level 3, 1 of their level 4, and 1 of their
//!   level 5 Digimon.
//!
//! Boxes:
//!
//! - effect[0] inherited trash reactor: gain 1 memory for the owner.
//!
//! - effect[1] `[Main]`: choose all independent Lv.3/Lv.4/Lv.5 deletes as one batch, then freshly
//!   place THIS Option under a [3M] host.
//!
//! - effect[2] `[Security]`: the same three exact-level deletes (no place).
//!
//! References: §4-22.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_071::DELETE_L3;
use crate::decision::prompt::catalog::ex7_071::DELETE_L4;
use crate::decision::prompt::catalog::ex7_071::DELETE_L5;
use crate::decision::prompt::catalog::ex7_071::PLACE_HOST;

/// `color_waiver`: while the controller has a [Three Musketeers]-trait Digimon in play (§4-22).
fn has_three_musketeers(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| {
            d.is_digimon() && crate::card_query::catalog::ex7_071::TRAIT_EXACT_1.matches(&d)
        })
    })
}

/// A field [Three Musketeers] Digimon (non-token — cards can't be placed under a token, §4-4-2).
fn is_three_musketeers_host(ctx: &Ctx, iid: Iid) -> bool {
    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.is_digimon()
            && !d.is_token()
            && crate::card_query::catalog::ex7_071::TRAIT_EXACT_1.matches(&d)
    })
}

/// Delete 1 opponent Digimon at EXACTLY `level`, appending the pick's `Op::Delete` to `ops`. A
/// missing level (no such opponent Digimon) contributes nothing (each level is independent).
fn delete_exact_level(
    ctx: &Ctx,
    level: u8,
    prompt: &PromptRef,
    ops: &mut Vec<Op>,
) -> Result<(), NeedDecision> {
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(level).max_level(level),
        false,
        prompt,
    )? {
        ops.push(Op::Delete { iid });
    }
    Ok(())
}

/// The three independent exact-level deletes (Lv.3 / Lv.4 / Lv.5), shared by [Main] and [Security].
fn delete_l3_l4_l5(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let mut ops = Vec::new();
    delete_exact_level(ctx, 3, &DELETE_L3, &mut ops)?;
    delete_exact_level(ctx, 4, &DELETE_L4, &mut ops)?;
    delete_exact_level(ctx, 5, &DELETE_L5, &mut ops)?;
    Ok(ops)
}

/// The inherited-slot reactor: when an effect trashes this dv card, the owner gains 1 memory.
fn on_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: owner,
        delta: 1,
    }]))
}

/// `[Main]`: delete 1 opponent Lv.3 + 1 Lv.4 + 1 Lv.5, then place this Option under a [3M] Digimon.
fn main_delete_place(ctx: &Ctx) -> RunResult {
    let deletes = delete_l3_l4_l5(ctx)?;
    if deletes.is_empty() {
        return place_under_three_musketeers(ctx);
    }
    Ok(Outcome::then_sequence(deletes, |ctx, _applied| {
        place_under_three_musketeers(ctx)
    }))
}

/// The host is chosen after the complete Lv.3/Lv.4/Lv.5 delete batch resolves.
fn place_under_three_musketeers(ctx: &Ctx) -> RunResult {
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| is_three_musketeers_host(ctx, iid.clone()))
        .collect();
    if !hosts.is_empty()
        && let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST)?
            .into_iter()
            .next()
    {
        return Ok(Outcome::Sequence(vec![Op::PlaceThisOptionUnderDigimon {
            host,
        }]));
    }
    Ok(Outcome::Nothing)
}

/// `[Security]`: delete 1 opponent Lv.3 + 1 Lv.4 + 1 Lv.5.
fn security_delete(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(delete_l3_l4_l5(ctx)?))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-071",
    name: "ハリケーンビスショット",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::THREE_MUSKETEERS],
    color_waiver: Some(has_three_musketeers),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's level 3, 1 of their level 4, and 1 of their level 5 Digimon. Then, place this card as the bottom digivolution card of 1 of your [Three Musketeers] trait Digimon.",
                "【メイン】Lv.3とLv.4とLv.5の相手のデジモン1体ずつを消滅させる。その後、このカードを特徴に「三銃士」を持つ自分のデジモン1体の進化元の下に置く。",
                "【主要】消滅對方Lv.3和Lv.4和Lv.5的數碼寶貝各1隻。之後，將這張卡片放置在我方1隻擁有「三槍手」特徵的數碼寶貝的進化元下面。",
                "【主要】消灭对方1只Lv.3的数码宝贝、1只Lv.4的数码宝贝和1只Lv.5的数码宝贝。此后，将此卡牌置于我方1只拥有“三枪手”特征的数码宝贝进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's level 3, 1 of their level 4, and 1 of their level 5 Digimon.",
                "【セキュリティ】Lv.3とLv.4とLv.5の相手のデジモン1体ずつを消滅させる。",
                "【安全區】消滅對方Lv.3和Lv.4和Lv.5的數碼寶貝各1隻。",
                "【安防】消灭对方1只Lv.3的数码宝贝、1只Lv.4的数码宝贝和1只Lv.5的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from digivolution cards, gain 1 memory.",
                "このカードが進化元から効果で破棄されたとき、メモリー+1。",
                "這張卡片因效果而從進化元中被廢除時，記憶體+1。",
                "当此卡牌因效果从进化源中被丢弃时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_trashed_gain_memory(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_place(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MUSK: CardDef = CardDef {
        number: "T-MUSK",
        name: "Muskmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static L6: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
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
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    static L5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    /// The only way to reach effect[0] from the engine: an Option whose `[Main]` trashes the top
    /// digivolution card of your first Digimon, which is what "effects trash this card from
    /// digivolution cards" means. Purple, so the [3M] host on the board satisfies its colour need.
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashermon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(iid) = ctx
                    .all_digimons(crate::FilterData::your_digimon())
                    .first()
                    .cloned()
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashTopDigivolution { iid, count: 1 },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &MUSK, &L3, &L4, &L5, &L6, &TRASHER])
    }

    // [Main]: the three exact-level deletes, then place this Option under the [3M] host. The Purple
    // colour requirement is waived by the [3M] Digimon in play.
    #[test]
    fn main_deletes_and_places_under_host() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-MUSK"])); // the [3M] host (a Lv.5, but it is YOURS)
        g.players[0].hand = vec!["EX7-071".into()];
        g.players[1].battle.push(inst(20, &["T-L3"]));
        g.players[1].battle.push(inst(21, &["T-L4"]));
        g.players[1].battle.push(inst(22, &["T-L5"]));
        g.players[1].battle.push(inst(23, &["T-L6"])); // no leg targets a Lv.6
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(DELETE_L3.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![20])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(DELETE_L4.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![21])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(DELETE_L5.text())
        );
        assert!(
            e.game().players[1].battle.iter().any(|i| i.iid == 20),
            "Lv.3 remains selectable-state until every delete target is chosen"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![22])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(PLACE_HOST.text())
        );
        assert_eq!(
            e.game().players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![23],
            "the complete delete batch resolved before the fresh host pick"
        );
        assert!(
            ["T-L3", "T-L4", "T-L5"]
                .into_iter()
                .all(|card| e.game().players[1].trash.iter().any(|c| c == card))
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![23],
            "one of each of Lv.3/4/5 went; the Lv.6 stayed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .stack(),
            vec!["EX7-071".to_string(), "T-MUSK".to_string()],
            "the used Option became the BOTTOM digivolution card"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX7-071"),
            "it went under the host instead of to the trash"
        );
        assert_eq!(c.memory, 4, "10 − the Option's cost 6");
    }

    // A level with no opponent Digimon contributes nothing and raises no decision at all.
    #[test]
    fn a_missing_level_contributes_nothing() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-MUSK"]));
        g.players[0].hand = vec!["EX7-071".into()];
        g.players[1].battle.push(inst(20, &["T-L3"])); // only a Lv.3 is present
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![20]), Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert!(c.players[1].battle.is_empty());
        assert_eq!(
            c.players[0].battle[0].stack(),
            ["EX7-071".to_string(), "T-MUSK".to_string()],
            "a missing Lv.4/Lv.5 does not skip the independent place clause"
        );
    }

    // effect[0]: while EX7-071 sits as a digivolution card, an effect trashing it gains its owner
    // 1 memory.
    #[test]
    fn trashed_from_dv_gains_memory() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX7-071", "T-MUSK"]));
        g.players[0].hand = vec!["T-TRASH".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .stack(),
            vec!["T-MUSK".to_string()],
            "the digivolution card was trashed"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "EX7-071"));
        assert_eq!(
            c.memory, 5,
            "5 − the trasher's cost 1 + the 1 memory gained"
        );
    }

    // [Security]: exactly one Lv.3 + one Lv.4 + one Lv.5 opponent Digimon are deleted; a Lv.6 is not
    // a target. The security card's controller is p1, so it deletes p0's Digimon.
    #[test]
    fn security_deletes_one_each_of_l3_l4_l5() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-L6"])); // the attacker — no leg targets a Lv.6
        g.players[0].battle.push(inst(2, &["T-L3"]));
        g.players[0].battle.push(inst(3, &["T-L4"]));
        g.players[1].security = vec!["EX7-071".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            // The Lv.5 leg has no candidate, so it raises no decision.
            &[Answer::Iids(vec![2]), Answer::Iids(vec![3])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![1],
            "the Lv.3 and Lv.4 went; the Lv.6 attacker stayed"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "EX7-071"));
    }
}
