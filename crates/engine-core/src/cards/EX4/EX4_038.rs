//! EX4-038 Agumon（アグモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Reptile], Virus.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Greymon] in its
//!         name and 1 Digimon card with [Gabumon], [Garurumon], or [Omnimon] in its name among them
//!         to your hand. Place the rest on top of your deck in any order.
//! Inherited: [Your Turn][Once Per Turn] When one of your other Digimon digivolves, gain 1 memory.
//! Security: (none)
//! Q&A: Q3486/Q3488 — even one applicable card can be added. Q3487/Q3489 — you MUST add as many as
//!      possible (both slots forced when both present), so each group is min 1 / max 1 (BT5-007 idiom).

use crate::card_query::catalog::ex4_038 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_038::GROUP_GREYMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_038::GROUP_GABU_GARU_OMNI;

use crate::decision::prompt::catalog::ex4_038::REVEAL_PROMPT;

fn greymon_named(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_CONTAINS_GREYMON)
}

fn gab_garu_omni_named(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
        && (d.matches_name(&query::NAME_CONTAINS_GABUMON)
            || d.matches_name(&query::NAME_CONTAINS_GARURUMON)
            || d.matches_name(&query::NAME_CONTAINS_OMNIMON))
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckTop,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_GREYMON.clone()),
                    eligible: eligible_where(&greymon_named),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_GABU_GARU_OMNI.clone()),
                    eligible: eligible_where(&gab_garu_omni_named),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckTop,
            }]))
        },
    ))
}

fn inherited_other_digivolve_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if dv == me {
        return Ok(Outcome::Nothing); // "one of your OTHER Digimon"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-038",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your other Digimon digivolves, gain 1 memory.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが進化したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方其他數碼寶貝進化時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝进化时，内存值+1。",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Greymon] in its name and 1 Digimon card with [Gabumon], [Garurumon], or [Omnimon] in its name among them to your hand. Place the rest on top of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「グレイモン」を含むデジモンカード1枚と名称に「ガブモン」か「ガルルモン」か「オメガモン」を含むデジモンカード1枚を手札に加える。残りは好きな順番でデッキの上に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「暴龍獸」的數碼寶貝卡和1張名稱包含「加布獸」或「加魯魯獸」或「奧米加獸」的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組上面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“暴龙兽”的数码宝贝卡牌和1张名称中包含“加布兽”或“加鲁鲁兽”或“奥米加兽”的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最上方。",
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
            When::WhenYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_other_digivolve_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GARURUMON: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A black Lv.3 source + a black Lv.4 target with a line accepting it (for the inherited test).
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TARGET4: CardDef = CardDef {
        number: "T-TGT4",
        name: "Target4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: add one [Greymon] and one [Garurumon]; the rest go to the deck TOP.
    #[test]
    fn adds_greymon_and_garurumon_rest_to_top() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &GARURUMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // Top 3 (offset 0,1,2) = GREYMON, GARURUMON, FILLER.
        g.players[0].hand = vec!["EX4-038".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-GARU".into(), "T-GREY".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-GREY"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-GARU"));
        // FILLER put back on TOP of the deck (deck tail = top).
        assert_eq!(
            c.players[0].deck.last().map(|card| card.number()),
            Some(&"T-FILL".to_string())
        );
    }

    // Inherited [Your Turn][OPT]: another of your Digimon digivolving gains 1 memory.
    #[test]
    fn inherited_other_digivolve_gains_memory() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &FILLER, &SRC3, &TARGET4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        // Carrier of Agumon's inherited box (a Lv.4 top over the buried EX4-038 = inherited live).
        g.players[0].battle.push(inst(1, &["EX4-038", "T-GREY"]));
        // Another friendly Lv.3 to digivolve into a Lv.4 target in hand.
        g.players[0].battle.push(inst(2, &["T-SRC3"]));
        g.players[0].hand = vec!["T-TGT4".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2
            }),
            StepResult::Idle
        );
        // Digivolve cost 0; the inherited box adds +1 memory (another Digimon digivolved).
        assert_eq!(e.committed().memory, before + 1);
    }
}
