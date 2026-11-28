//! EX1-064 Piedmon（ピエモン） — Digimon / Purple / Lv.6 / DP 11000 / play cost 12 / Mega / Virus / [Wizard].
//! Digivolve: Purple Lv.5: Cost 3.
//! Effect: [On Play] Delete 4 of your opponent's unsuspended level 4 or lower Digimon.
//!         [Your Turn][Once Per Turn] When one of your opponent's Digimon is deleted, ＜Draw 1＞.
//!         (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q3250: even if multiple Digimon are deleted simultaneously, the `[Your Turn]` box draws at most
//!          1 card per turn (its `[Once Per Turn]` cap) — so the `[On Play]` delete-4 that itself
//!          deletes several opponent Digimon still draws only 1.
//!
//! References: Q2131.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_064::DELETE_PICK;

fn on_play_delete_four(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon().max_level(4).suspended(false);
    let eligible = ctx.all_digimons(filter.clone()).len();
    if eligible == 0 {
        return Ok(Outcome::Nothing);
    }
    // "Delete 4" = mandatory as-possible: pick exactly min(4, eligible).
    let n = 4.min(eligible) as u8;
    let chosen = ctx.pick_digimons_prompt(filter, n, n, &DELETE_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: chosen }.into_ops(),
    ))
}

fn your_turn_draw_on_opp_deletion(ctx: &Ctx) -> RunResult {
    if opponent_digimon_deleted_on_your_turn(ctx) {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX1-064",
    name: "ピエモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your opponent's Digimon is deleted, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】［ターンに1回］相手のデジモンが消滅したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】［每回合1次］對方的數碼寶貝消滅時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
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
                "[On Play] Delete 4 of your opponent's unsuspended level 4 or lower Digimon.",
                "【登場時】Lv.4以下のアクティブ状態の相手のデジモン4体を消滅させる。",
                "【登場時】消滅對方4隻Lv.4以下活動狀態的數碼寶貝。",
                "【登场时】消灭对方4只处于活跃状态的等级不高于Lv.4的数码宝贝。",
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
                run: |ctx| on_play_delete_four(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // Q3250: at most 1 draw per turn
                condition: None,
                run: |ctx| your_turn_draw_on_opp_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static PSRC: CardDef = CardDef {
        number: "T-PSRC",
        name: "Purplesrc",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &SMALL, &LV4, &LV5, &PSRC])
    }

    // [On Play] from hand: deletes the opponent's unsuspended Lv.≤4 Digimon (the Lv.5 and the
    // suspended one survive) — and Q3250: the multi-delete draws only 1 card total.
    #[test]
    fn on_play_deletes_unsuspended_le4_and_draws_one() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.phase = Phase::Main;
        g.memory = 12; // hard-play Piedmon (cost 12) → 0, turn doesn't end
        g.next_iid = 50;
        g.players[0].hand = vec!["EX1-064".into()];
        g.players[0].deck = vec!["T-PSRC".into(), "T-PSRC".into()];
        g.players[1].battle.push(inst(10, "T-SMALL", false)); // deleted
        g.players[1].battle.push(inst(11, "T-LV4", false)); // deleted
        g.players[1].battle.push(inst(12, "T-LV5", false)); // Lv.5 — survives
        g.players[1].battle.push(inst(13, "T-SMALL", true)); // suspended — survives
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            // Two unsuspended Lv.≤4 targets → pick exactly 2.
            r = e.answer_choice(Answer::Iids(vec![10, 11]));
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 11));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "Lv.5 survives"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 13),
            "suspended survives"
        );
        // Piedmon entered (1 hand card spent) + drew 1 from the [Your Turn] box (Q3250 cap = 1).
        assert_eq!(
            c.players[0].hand.len(),
            before - 1 + 1,
            "Q3250: exactly 1 draw despite 2 simultaneous deletions"
        );
    }

    // "Delete 4" is as-possible: with only 1 eligible target, delete that 1 (no forced 4).
    #[test]
    fn on_play_deletes_as_possible_when_fewer_than_four() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 3;
        g.phase = Phase::Main;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX1-064".into()];
        g.players[0].deck = vec!["T-PSRC".into()];
        g.players[1].battle.push(inst(10, "T-SMALL", false)); // the only unsuspended Lv.≤4
        g.players[1].battle.push(inst(12, "T-LV5", false)); // out of scope
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            // Exactly 1 eligible → the pick is forced (no free choice needed).
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 1 eligible was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.5 survives"
        );
    }
}
