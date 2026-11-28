//! BT6-047 Morphomon（モルフォモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Insectoid], Vaccine.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [On Deletion] Reveal the top 5 cards of your deck. Add 1 [Menoa Bellucci] and 1 Digimon
//!         card with [Eosmon] in its name among them to your hand. Place the remaining cards at the
//!         bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1433, §1-3-2.

use crate::card_query::catalog::bt6_047 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt6_047::GROUP_MENOA_BELLUCCI;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt6_047::GROUP_EOSMON_DIGIMON;

use crate::decision::prompt::catalog::bt6_047::REVEAL_PROMPT;

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_MENOA_BELLUCCI.clone()),
                    eligible: eligible_where(&|d| d.matches_name(&query::NAME_EXACT_1)),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_EOSMON_DIGIMON.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Digimon
                            && d.matches_name(&query::NAME_CONTAINS_EOSMON)
                    }),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-047",
    name: "モルフォモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Reveal the top 5 cards of your deck. Add 1 [Menoa Bellucci] and 1 Digimon card with [Eosmon] in its name among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【消滅時】自分のデッキの上から5枚オープンする。その中の「メノア・ベルッチ」と名称に「エオスモン」を含むデジモンカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【消滅時】從我方卡組最上面翻開5張卡片。將其中的「梅諾雅・貝魯奇」和名稱包含「厄俄斯獸」的數碼寶貝卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【消灭时】翻开我方卡组最上方的5张卡牌。将其中1张“梅诺瓦·贝卢奇”和1张名称中包含“厄俄斯兽”的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MENOA: CardDef = CardDef {
        number: "T-MENOA",
        name: "メノア・ベルッチ",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EOSMON: CardDef = CardDef {
        number: "T-EOS",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn delete_one(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killer",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };
    // §4-22: a red Digimon so the controller may USE the red KILLER Option ("without a matching
    // colour in play, `use_option` silently no-ops"). It is p0's own card, never a delete target.
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: reveal 5 incl. a [Menoa Bellucci] and an [Eosmon] → add both; rest to deck
    // bottom. Morphomon is p1's; p0 deletes it, so p1 is the [On Deletion] actor (reveals p1's deck).
    #[test]
    fn on_deletion_adds_menoa_and_eosmon() {
        let reg = Registry::new(vec![&CARD, &MENOA, &EOSMON, &FILLER, &KILLER, &RED]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn — p0 deletes
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[0].battle.push(inst(1, &["T-RED"])); // §4-22 colour for the red KILLER Option
        g.players[1].battle.push(inst(10, &["BT6-047"])); // p1's Morphomon (deletion target)
        // p1's deck top→down (5 revealed): Menoa(o0), Eosmon(o1), 3 fillers.
        g.players[1].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-EOS".into(),   // offset 1
            "T-MENOA".into(), // offset 0 = top
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MENOA".to_string()),
            "added Menoa Bellucci"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-EOS".to_string()),
            "added Eosmon"
        );
        // The 3 fillers went to the deck bottom (still in deck).
        assert_eq!(
            c.players[1].deck.iter().filter(|x| *x == "T-FILL").count(),
            3
        );
    }

    // Q1433: only an [Eosmon] among the revealed → still add it (the empty Menoa group adds nothing).
    #[test]
    fn on_deletion_adds_only_eosmon_when_no_menoa() {
        let reg = Registry::new(vec![&CARD, &EOSMON, &FILLER, &KILLER, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["T-KILL".into()];
        g.players[0].battle.push(inst(1, &["T-RED"])); // §4-22 colour for the red KILLER Option
        g.players[1].battle.push(inst(10, &["BT6-047"]));
        g.players[1].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-EOS".into(), // offset 0 = top, the only eligible
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-EOS".to_string()),
            "added Eosmon even with no Menoa Bellucci (Q1433)"
        );
    }
}
