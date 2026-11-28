//! BT13-014 Garudamon（ガルダモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Birdkin].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: 【登場時】【進化時】自分の手札から、登場コスト3以下の赤のテイマーカード1枚をコストを支払わずに登場できる。
//! Inherited: 【消滅時】DP6000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_014::DELETE_PICK;
use crate::decision::prompt::catalog::bt13_014::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_014::PLAY_PICK;

/// "a red Tamer card with a play cost of 3 or less" in hand.
fn red_tamer_le3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::Red)
        && d.is_play_cost_at_most(3)
}

fn play_red_tamer(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(red_tamer_le3))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(index, _)) = cands.get(pos) else {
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
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_delete_le6000(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT13-014",
    name: "ガルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BIRDKIN],
    effect_texts: &[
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
                "[On Deletion] Delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【消滅時】DP6000以下の相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻DP值6000以下的數碼寶貝。",
                "【消灭时】消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] You may play 1 red Tamer card with a play cost of 3 or less from your hand without paying the cost.",
                "【登場時】【進化時】自分の手札から、登場コスト3以下の赤のテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方手牌中，1張登場消耗值3以下的紅色馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张登场费用不高于3的红色驯兽师卡牌。",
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
                run: |ctx| play_red_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_red_tamer(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_delete_le6000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "大門知香",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: opting in plays a red Tamer (cost 2) from hand for free.
    #[test]
    fn on_play_plays_red_tamer_free() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-014".into(), "T-RT".into()];
        let mem_after_play = 8 - 7; // playing Garudamon for 7
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RT")),
            "the red Tamer was played"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RT"),
            "left the hand"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_after_play,
            "the Tamer was played for free"
        );
    }

    // [When Digivolving] (box #1, not [On Play]'s #0): digivolving via the base Red line also
    // fires the shared handler.
    #[test]
    fn when_digivolving_plays_red_tamer_free() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "T-SRC4",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT13-014".into(), "T-RT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RT")),
            "the red Tamer was played"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("BT13-014"));
    }

    // Inherited [On Deletion]: delete a ≤6000 opponent Digimon.
    #[test]
    fn inherited_on_deletion_deletes_le6000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        static ATK: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static TARGET: CardDef = CardDef {
            number: "T-TGT",
            name: "ターゲットモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &ATK, &TARGET]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push({
            let mut i = inst(1, &["BT13-014", "T-HOST"]);
            i.suspended = true;
            i
        });
        g.players[1].battle.push(inst(2, &["T-ATK"]));
        g.players[1].battle.push(inst(3, &["T-TGT"])); // ≤6000 → deletable by the inherited box
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted in battle"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the ≤6000 opp deleted by inherited box"
        );
    }
}
