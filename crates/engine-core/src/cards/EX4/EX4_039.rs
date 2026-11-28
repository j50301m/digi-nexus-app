//! EX4-039 Gabumon（ガブモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Reptile], Virus.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Garurumon] in its
//!         name and 1 Digimon card with [Agumon], [Greymon], or [Omnimon] in its name among them to
//!         your hand. Place the rest on top of your deck in any order.
//! Inherited: [Your Turn][Once Per Turn] When one of your other Digimon digivolves, gain 1 memory.
//! Security: (none)
//! Q&A: Q3488/Q3489 — one applicable card can still be added; you MUST add as many as possible.
//!
//! The [Garurumon]/[Agumon]|[Greymon]|[Omnimon] mirror of EX4-038 (same two-group reveal + same
//! inherited "other Digimon digivolves → +1 memory").

use crate::card_query::catalog::ex4_039 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_039::GROUP_GARURUMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex4_039::GROUP_AGU_GREY_OMNI;

use crate::decision::prompt::catalog::ex4_039::REVEAL_PROMPT;

fn garurumon_named(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_CONTAINS_GARURUMON)
}

fn agu_grey_omni_named(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
        && (d.matches_name(&query::NAME_CONTAINS_AGUMON)
            || d.matches_name(&query::NAME_CONTAINS_GREYMON)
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
                    label: GroupLabel::Text(GROUP_GARURUMON.clone()),
                    eligible: eligible_where(&garurumon_named),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_AGU_GREY_OMNI.clone()),
                    eligible: eligible_where(&agu_grey_omni_named),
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
    number: "EX4-039",
    name: "ガブモン",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Garurumon] in its name and 1 Digimon card with [Agumon], [Greymon], or [Omnimon] in its name among them to your hand. Place the rest on top of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ガルルモン」を含むデジモンカード1枚と名称に「アグモン」か「グレイモン」か「オメガモン」を含むデジモンカード1枚を手札に加える。残りは好きな順番でデッキの上に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「加魯魯獸」的數碼寶貝卡和1張名稱包含「亞古獸」或「暴龍獸」或「奧米加獸」的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組上面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“加鲁鲁兽”的数码宝贝卡牌和1张名称中包含“亚古兽”或“暴龙兽”或“奥米加兽”的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最上方。",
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

    // [On Play]: add one [Garurumon] and one [Agumon]; the rest go to the deck TOP.
    // A Lv.4 body to wear the buried Gabumon, and a second Digimon that will digivolve.
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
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
    static UP4: CardDef = CardDef {
        number: "T-UP4",
        name: "Up4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [Your Turn][OPT] (effect index 1): another of your Digimon digivolving gains you 1
    // memory — so the net cost of a 2-cost digivolve is 1.
    #[test]
    fn inherited_other_digivolve_gains_memory() {
        let reg = Registry::new(vec![
            &CARD, &GARURUMON, &AGUMON, &FILLER, &HOST4, &SRC3, &UP4,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-039", "T-HOST4"])); // the carrier wearing the box
        g.players[0].battle.push(inst(2, &["T-SRC3"])); // the OTHER Digimon that digivolves
        g.players[0].hand = vec!["T-UP4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-UP4"),
            "the other Digimon digivolved"
        );
        assert_eq!(
            c.memory,
            6 - 2 + 1,
            "line cost 2 paid, then the inherited box gained 1 memory back"
        );
    }

    #[test]
    fn adds_garurumon_and_agumon_rest_to_top() {
        let reg = Registry::new(vec![&CARD, &GARURUMON, &AGUMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // Top 3 (offset 0,1,2) = GARURUMON, AGUMON, FILLER.
        g.players[0].hand = vec!["EX4-039".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-AGU".into(), "T-GARU".into()];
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
        assert!(c.players[0].hand.iter().any(|x| x == "T-GARU"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-AGU"));
        assert_eq!(
            c.players[0].deck.last().map(|card| card.number()),
            Some(&"T-FILL".to_string()),
            "rest → deck top"
        );
    }

    // Only one applicable category present (Q3488): add just that one.
    #[test]
    fn adds_only_the_present_category() {
        let reg = Registry::new(vec![&CARD, &GARURUMON, &AGUMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // Top 3 = GARURUMON, FILLER, FILLER — only the [Garurumon] group has an option.
        g.players[0].hand = vec!["EX4-039".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-GARU".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-GARU"));
    }
}
