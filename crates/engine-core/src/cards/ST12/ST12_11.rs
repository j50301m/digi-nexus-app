//! ST12-11 Gankoomon（ガンクゥモン） — Black Digimon, Lv.6, DP 11000, play cost 12, Mega, [Holy Warrior]/[Royal
//! Knight], Data.
//! Digivolve: 3 from a Lv.5 Black OR Red.
//! Effect: [When Digivolving] You may play 1 [Huckmon] or 1 Digimon card with [Sistermon] in its
//!         name in your trash without paying its memory cost.
//!         [Your Turn][Once Per Turn] When you play another Digimon by an effect, ＜De-Digivolve 1＞
//!         up to 2 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - [When Digivolving]: A0c/A0d — play 1 Digimon from the TRASH for free whose name is exactly
//!   [Huckmon] OR contains [Sistermon].

use crate::card_query::catalog::st12_11 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st12_11::DE_DIGIVOLVE;
use crate::decision::prompt::catalog::st12_11::PLAY_FROM_TRASH;

/// 「ハックモン」か名称に「シスタモン」を含む — the bare bracket is the EXACT name and the
/// Sistermon half is a substring, faithful to the printed line. 完全同一名称: this card carries
/// no [Appmon] trait, so the 「ハックモン」 it names is the one without it (BT24-067 is a
/// different name to this line). Written here rather than in a shared helper because the
/// referrer is THIS card.
fn huckmon_exact_or_sistermon_digimon(def: LiveCard<'_>) -> bool {
    def.is_digimon_card() && (query::HUCKMON.matches(&def) || query::SISTERMON.matches(&def))
}

fn play_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        huckmon_exact_or_sistermon_digimon,
        &PLAY_FROM_TRASH,
    )
}

fn on_played_by_effect(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller || *iid == self_iid {
            return false; // "another Digimon you played by an effect"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    // The trigger fires (mandatory); the player chooses up to 2 of the opponent's Digimon to
    // ＜De-Digivolve 1＞. Returning ops (possibly empty) consumes the [Once Per Turn] use.
    let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), 0, 2, &DE_DIGIVOLVE)?;
    let ops = Simultaneous::DeDigivolve { targets, max: 1 }.into_ops();
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "ST12-11",
    name: "ガンクゥモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 [Huckmon] or 1 Digimon card with [Sistermon] in its name in your trash without paying its memory cost.",
                "【進化時】自分のトラッシュから、「ハックモン」か名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方廢卡區中，1張「哈克獸」或名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张“哈克兽”或名称中包含“修女兽”的数码宝贝卡牌。",
            ),
        },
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
                "[Your Turn][Once Per Turn] When you play another Digimon by an effect, ＜De-Digivolve 1＞ up to 2 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
                "【自分のターン】［ターンに1回］効果で他の自分のデジモンが登場したとき、相手のデジモン2体までを≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）。",
                "【我方回合】［每回合1次］我方其他數碼寶貝因效果而登場時，將對方至多2隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝通过效果登场时，将对方的最多2只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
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
                run: |ctx| play_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_played_by_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK5: CardDef = CardDef {
        number: "T-BLACK5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAVIOR: CardDef = CardDef {
        number: "T-SAVIOR",
        name: "セイバーハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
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
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &BLACK5, &HUCK, &SAVIOR, &OPP3, &OPP4])
    }

    #[test]
    fn digivolving_plays_huckmon_then_de_digivolves_two_opponents() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 12;
        g.players[0].battle.push(stack_of(1, &["T-BLACK5"])); // Lv.5 black base
        g.players[0].hand = vec!["ST12-11".into()];
        // Trash holds Huckmon (a candidate) and SaviorHuckmon (NOT — [Huckmon] is the exact name).
        g.players[0].trash = vec!["T-HUCK".into(), "T-SAVIOR".into()];
        // Two opponent Digimon, each with a digivolution card under the top.
        g.players[1]
            .battle
            .push(stack_of(10, &["T-OPP3", "T-OPP4"]));
        g.players[1]
            .battle
            .push(stack_of(11, &["T-OPP3", "T-OPP4"]));
        g.next_iid = 100; // the played Huckmon gets a fresh iid (≠ the manual iids 1/10/11)
        let mut e = Engine::new(g, &reg);
        // Digivolve into Gankoomon (only the black line qualifies → no line-choice prompt).
        // [When Digivolving] offers playing a trash Digimon — only Huckmon is a candidate.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Gate: accept the "Play 1 Huckmon/Sistermon?" yes/no, then pick the sole candidate.

        // Play Huckmon from trash (candidate index 0) → effect-play → WhenPlayedByEffect fires.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // ＜De-Digivolve 1＞ both opponent Digimon.
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        let c = e.committed();
        // Huckmon entered the field (played for free from the trash).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HUCK"))
        );
        // Each opponent lost its top card (de-digivolved to the Lv.3 base).
        let opp_stack = |iid: crate::Iid| {
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .map(|i| i.stack().len())
        };
        assert_eq!(opp_stack(10), Some(1));
        assert_eq!(opp_stack(11), Some(1));
    }

    // 完全同一名称 ②: two cards print 「ハックモン」 and the official rule makes them different
    // names — the [Appmon] one is not the 「ハックモン」 a non-[Appmon] card's line names, and
    // ST12-11 ガンクゥモン carries no [Appmon] trait. Revert `name_is_for(&CARD, …)` to plain
    // `name_is` → BT24-067 becomes a candidate and the first half fails.
    #[test]
    fn only_the_non_appmon_huckmon_is_a_candidate() {
        fn played(trash: &'static CardDef) -> bool {
            let reg = Registry::new(vec![
                &CARD,
                &BLACK5,
                trash,
                &crate::cards::card_bt23_006::CARD,
                &crate::cards::card_bt24_067::CARD,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 12;
            g.players[0].battle.push(stack_of(1, &["T-BLACK5"]));
            g.next_iid = 100;
            g.players[0].hand = vec!["ST12-11".into()];
            g.players[0].trash = vec![(trash.number.to_string()).into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            // Answer whatever comes: the play gate, the card to play, the pending-effect order
            // (the played card's own [On Play] vs this card's ＜De-Digivolve＞), and that trigger
            // with no opponent Digimon to take.
            for _ in 0..12 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let kind = e.decision().map(|d| d.kind.selection_kind().clone());
                r = match kind {
                    Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(true)),
                    Some(DecisionKind::ChoosePendingEffect { options }) => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    Some(DecisionKind::ChooseCards { .. }) => {
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    Some(DecisionKind::ChooseDigimon { .. }) => {
                        e.answer_choice(Answer::Iids(Vec::new()))
                    }
                    other => panic!("unexpected decision {other:?}"),
                };
            }
            // A stall or a rejected answer would otherwise read as "the line did not fire".
            assert_eq!(r, StepResult::Idle, "the action never settled");
            assert!(e.decision().is_none(), "a question is still pending");
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(trash.number))
        }
        assert!(
            !played(&crate::cards::card_bt24_067::CARD),
            "the [Appmon] ハックモン is a different name — ガンクゥモン's line does not reach it"
        );
        assert!(
            played(&crate::cards::card_bt23_006::CARD),
            "the non-[Appmon] ハックモン is the card that line names"
        );
    }

    #[test]
    fn saviorhuckmon_is_not_a_huckmon_candidate() {
        // [Huckmon] means the card named exactly "Huckmon" — SaviorHuckmon (name contains Huckmon
        // but isn't it) and a non-Sistermon don't qualify, so nothing is offered / played.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 12;
        g.players[0].battle.push(stack_of(1, &["T-BLACK5"]));
        g.next_iid = 100;
        g.players[0].hand = vec!["ST12-11".into()];
        g.players[0].trash = vec!["T-SAVIOR".into()]; // only SaviorHuckmon → no candidate
        let mut e = Engine::new(g, &reg);
        // No trash candidate and no opponent Digimon ⇒ the whole digivolve resolves with no prompt.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|x| x == "T-SAVIOR")); // still in trash, not played
    }
}
