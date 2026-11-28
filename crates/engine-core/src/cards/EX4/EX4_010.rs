//! EX4-010 BlackWarGrowlmon（ブラックメガログラウモン） — digimon / red·purple / Lv.5 / DP 8000 / play 8 / Ultimate / Virus / [Cyborg].
//! Digivolve: colors red·purple; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕『名称に「グラウモン」を含むLv.4』から3
//! 【進化時】お互いのデッキの上から3枚破棄する。その後、DPの合計が3000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅させる。お互いのトラッシュ合計10枚ごとに、このDP消滅効果の上限+2000。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_010::DELETE_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![
            Op::TrashTopDeck { player: me, n: 3 },
            Op::TrashTopDeck {
                player: 1 - me,
                n: 3,
            },
        ],
        |ctx, _| {
            let total = ctx.game.trash_len(ctx.controller) + ctx.game.trash_len(1 - ctx.controller);
            let cap =
                CardNumber::new(3000_i32).plus(CardNumber::new((total / 10) as i32).times(2000));
            let targets = ctx.pick_digimons_sum_capped_prompt(
                Filter::opponent_digimon(),
                cap.plus(ctx.dp_deletion_cap_bonus()),
                &DELETE_PICK,
            )?;
            Ok(Outcome::Sequence(
                Simultaneous::Delete { targets }.into_ops(),
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-010",
    name: "ブラックメガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グラウモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Trash the top 3 cards of both players' decks. Then, choose any number of your opponent's Digimon so that their DP total is up to 3000 and delete them. For every 10 total cards in both players' trashes, add 2000 to the maximum this DP-based deletion effect can delete.",
            "【進化時】お互いのデッキの上から3枚破棄する。その後、DPの合計が3000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅させる。お互いのトラッシュ合計10枚ごとに、このDP消滅効果の上限+2000。",
            "【進化時】從雙方卡組最上面廢除3張卡片。之後，選擇對方DP值合計3000以下的數碼寶貝，消滅全數所選擇的數碼寶貝。雙方的廢卡區合計每有10張卡片，此DP消滅效果的上限+2000。",
            "【进化时】丢弃双方卡组最上方的3张卡牌。此后，选择对方DP合计不高于3000的数码宝贝，消灭所有被选中的数码宝贝。双方的废弃区中合计每有10张卡牌，此DP消灭效果的上限+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GROWLMON: CardDef = CardDef {
        number: "T-GROWL",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolving_mills_and_deletes_within_boosted_cap() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-GROWL"]));
        g.players[0].hand = vec!["EX4-010".into()];
        // Pre-existing trash: 14 + (after mill) 3 + 3 = 20 → +4000 → cap 7000.
        g.players[0].trash = vec!["T-FILL".into(); 14];
        g.players[0].deck = vec!["T-FILL".into(); 6]; // survives digivolve draw + mill 3
        g.players[1].deck = vec!["T-FILL".into(); 6];
        // A DP-6000 opponent Digimon — deletable only because the cap boosts to 7000.
        g.players[1].battle.push(inst(10, &["T-GROWL"])); // DP 5000
        g.players[1].battle.push(inst(11, &["T-GROWL"])); // DP 5000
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
                // The digivolve offers cost lines "3" (Growlmon special) / "4" (colour) — pick the first.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimonSumCapped { dp_cap, .. } => {
                    // Confirm the boosted cap, then delete iid 10 (5000 ≤ 7000).
                    assert_eq!(e.game().players[0].trash.len(), 17);
                    assert_eq!(e.game().players[1].trash.len(), 3);
                    assert_eq!(dp_cap, 7000, "cap boosted by +4000 for 20 total trash");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "deleted the DP-5000 Digimon"
        );
    }
}
