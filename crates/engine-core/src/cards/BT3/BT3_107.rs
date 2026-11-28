//! BT3-107 Looking Back on the Good Times（あの頃はよかった） — Black Option, play cost 4.
//! Effect: [Main] Trigger ＜De-Digivolve 1＞ on 1 of your opponent's Digimon. (Trash a card from the
//!         top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a
//!         level 3 Digimon, you can't trash any more cards.) Then, if that Digimon's play cost is 4
//!         or less, delete it.
//! Inherited: (none)
//! Security: [Security] Add this card to your hand.
//!
//! References: §15-8-3-7, §16-12.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_107::DEDIGIV_PICK;

fn looking_back(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve {
            iid: target.clone(),
            max: 1,
        }],
        move |ctx, _applied| delete_if_cheap(ctx, target),
    ))
}

/// "Then, if that Digimon's play cost is 4 or less, delete it." — the current play cost
///  of `target`'s top when this step resolves. A missing cost = not ≤ 4 (no delete); a
/// target no longer on the field ⇒ nothing.
fn delete_if_cheap(ctx: &Ctx, target: Iid) -> RunResult {
    let cost =
        top_card_def(ctx.game, ctx.registry, &target).map_or(CardNumber::ABSENT, |d| d.play_cost());
    Ok(if cost.matches(|c| c <= 4) {
        Outcome::Sequence(vec![Op::Delete { iid: target }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT3-107",
    name: "あの頃はよかった",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to your hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trigger ＜De-Digivolve 1＞ on 1 of your opponent's Digimon. (Trash a card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.) Then, if that Digimon's play cost is 4 or less, delete it.",
                "【メイン】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。その後、そのデジモンが登場コスト4以下のとき、消滅させる。",
                "【主要】將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。之後，該數碼寶貝的登場消耗值在4以下時，使其消滅。",
                "【主要】将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。此后，当该数码宝贝的登场费用不高于4时，将其消灭。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| looking_back(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3), // ≤ 4 → a resulting Lv.3 top would be deleted
        ..CardDef::EMPTY
    };
    static LV4_EXPENSIVE: CardDef = CardDef {
        number: "T-LV4E",
        name: "Lv4Expmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7), // > 4
        ..CardDef::EMPTY
    };
    static LV4_CHEAP: CardDef = CardDef {
        number: "T-LV4C",
        name: "Lv4Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4), // exactly 4 → deleted when it becomes the top
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7), // > 4
        ..CardDef::EMPTY
    };
    // A black Digimon source on p0 satisfies the §4-22 colour requirement.
    static BLACK_SRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Black Source",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn setup() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(5, &["T-BSRC"]));
        g.players[0].hand = vec!["BT3-107".into()];
        g
    }

    // The ＜De-Digivolve 1＞ is BLOCKED (the target "isn't affected by ＜De-Digivolve＞
    // effects" — BT11-069 `Immunity::DeDigivolve`), so the cost-7 Lv.5 stays on top of the cost-4
    // Lv.4. The continuation reads the real top: cost 7 > 4 ⇒ NOT deleted. (A guess at the
    // post-peel top would have read the cost-4 under-card and deleted it.)
    #[test]
    fn blocked_dedigivolve_reads_the_unchanged_top_and_does_not_delete() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4_CHEAP, &LV5, &BLACK_SRC]);
        let mut g = setup();
        let mut shielded = stack_of(10, &["T-LV4C", "T-LV5"]);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeDigivolve),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![10]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        let t = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the shielded target survives");
        assert_eq!(
            t.stack(),
            vec!["T-LV4C".to_string(), "T-LV5".to_string()],
            "the ＜De-Digivolve 1＞ was blocked — the stack is unchanged"
        );
        assert!(
            c.players[1].trash.is_empty(),
            "nothing was de-digivolved and nothing was deleted"
        );
    }

    // Lv.5 over Lv.4(cost 4): ＜De-Digivolve 1＞ peels the Lv.5, leaving the cost-4 Lv.4 top →
    // play cost ≤ 4 → deleted. (Revert the conditional delete and the Lv.4 survives.)
    #[test]
    fn dedigivolve_then_delete_when_resulting_cost_le4() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4_CHEAP, &LV5, &BLACK_SRC]);
        let mut g = setup();
        g.players[1].battle.push(stack_of(10, &["T-LV4C", "T-LV5"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![10]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the resulting cost-4 Lv.4 Digimon was deleted"
        );
    }

    // Lv.5(cost 7) over Lv.4(cost 4): ＜De-Digivolve 1＞ leaves the Lv.5... wait — the Lv.5 is on
    // top; peeling it leaves the cost-4 Lv.4. Use a stack where the resulting top costs > 4: Lv.5
    // over Lv.4 where the Lv.5 stays. Here the under-card is the Lv.5 (cost 7), top is a higher
    // card — model: top Lv.5 (cost 7) over Lv.5 (cost 7) → resulting cost 7 > 4 → NOT deleted.
    #[test]
    fn no_delete_when_resulting_cost_gt4() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4_CHEAP, &LV5, &BLACK_SRC]);
        let mut g = setup();
        // Lv.5(cost 7) over Lv.5(cost 7): peel the top Lv.5, resulting top = the Lv.5 under-card
        // (cost 7) → > 4 → no delete (but it IS de-digivolved).
        g.players[1].battle.push(stack_of(10, &["T-LV5", "T-LV5"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![10]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        let t = c.players[1].battle.iter().find(|i| i.iid == 10).expect("t");
        assert_eq!(t.stack().len(), 1, "one card was de-digivolved");
        assert_eq!(
            t.stack_top().map(String::as_str),
            Some("T-LV5"),
            "the Lv.5 (cost 7) is the resulting top — not deleted (> 4)"
        );
    }

    // Regression: "that Digimon's play cost" is its CURRENT play cost (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). A cost-7 Lv.5 under a −3 play-cost buff
    // costs 4 NOW ⇒ deleted. (The printed read answered 7 and let it live.)
    #[test]
    fn delete_when_current_cost_le4_only_by_play_cost_buff() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4_CHEAP, &LV5, &BLACK_SRC]);
        let mut g = setup();
        let mut t = stack_of(10, &["T-LV5", "T-LV5"]); // printed cost 7 stays the top after the peel
        t.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-3),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(t);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "cost 7 − 3 = 4 NOW ⇒ deleted"
        );
    }

    // A single Lv.4(cost 4) with no digivolution cards: ＜De-Digivolve 1＞ can't peel (no under-card),
    // so the top is UNCHANGED — its own cost 4 ≤ 4 → deleted (the continuation reads the same top
    // it started with).
    #[test]
    fn delete_when_no_digivolution_cards_and_top_cost_le4() {
        let reg = Registry::new(vec![&CARD, &LV4_CHEAP, &BLACK_SRC]);
        let mut g = setup();
        g.players[1].battle.push(stack_of(10, &["T-LV4C"])); // bare Lv.4, cost 4
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![10]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the bare cost-4 Lv.4 (cost unchanged, ≤ 4) was deleted"
        );
    }

    // Lv.4(cost 7) over Lv.3(cost 3): ＜De-Digivolve 1＞ peels the Lv.4 (top level ≥ 4), resulting
    // top Lv.3 (cost 3 ≤ 4) → deleted. Covers the "resulting top is a Lv.3" branch.
    #[test]
    fn delete_when_resulting_top_is_level3_cost_le4() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4_EXPENSIVE, &BLACK_SRC]);
        let mut g = setup();
        g.players[1].battle.push(stack_of(10, &["T-LV3", "T-LV4E"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![10]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "de-digivolved to a cost-3 Lv.3 (≤ 4) → deleted"
        );
    }

    // [Security] adds this card to its owner's hand.
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &BLACK_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-BSRC"]));
        g.players[1].security = vec!["BT3-107".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT3-107"));
    }
}
