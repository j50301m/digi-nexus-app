//! BT13-011 Aquilamon（アクィラモン） — digimon / red / Lv.4 / DP 5000 / play 5 / Champion / Free / [Giant Bird].
//! Digivolve: colors red; cost 2; level 3.
//! Effect: 【登場時】【進化時】DP3000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【消滅時】≪1ドロー≫（自分のデッキからカードを1枚引く）
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_011::DELETE_PICK;

fn delete_le3000(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT13-011",
    name: "アクィラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    effect_texts: &[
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
                "[On Play][When Digivolving] Delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【登場時】【進化時】DP3000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值3000以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP不高于3000的数码宝贝。",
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
                "[On Deletion] ＜Draw 1＞ (Draw 1 card from your deck.)",
                "【消滅時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
                "【消滅時】《1抽》（從我方的卡組中抽取1張卡片）",
                "【消灭时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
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
                run: |ctx| delete_le3000(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le3000(ctx),
            },
        ),
        // Inherited: [On Deletion] ＜Draw 1＞.
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: deletes a ≤3000 opponent Digimon, leaving a >3000 one.
    #[test]
    fn on_play_deletes_le3000() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-011".into()];
        g.players[1].battle.push(inst(10, &["T-SML"])); // ≤3000 → deletable
        g.players[1].battle.push(inst(11, &["T-BIG"])); // >3000 → safe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤3000 targetable"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤3000 opp deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >3000 opp survives"
        );
    }

    // [When Digivolving] (box #1, not [On Play]'s #0): digivolving via the base Red line also
    // fires the shared handler.
    #[test]
    fn when_digivolving_deletes_le3000() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "T-SRC3",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT13-011".into()];
        g.players[1].battle.push(inst(10, &["T-SML"])); // ≤3000 → deletable
        g.players[1].battle.push(inst(11, &["T-BIG"])); // >3000 → safe
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("BT13-011"));
    }

    // Inherited [On Deletion]: ＜Draw 1＞ when the host carrying Aquilamon is deleted.
    #[test]
    fn inherited_on_deletion_draws() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static ATK: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &ATK]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's host
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push({
            let mut i = inst(1, &["BT13-011", "T-HOST"]);
            i.suspended = true;
            i
        });
        g.players[1].battle.push(inst(2, &["T-ATK"]));
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted in battle"
        );
        assert_eq!(
            c.players[0].hand.len(),
            before + 1,
            "inherited ＜Draw 1＞ fired"
        );
    }
}
