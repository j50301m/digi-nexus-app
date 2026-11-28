//! BT13-087 Dynasmon（デュナスモン） — Digimon / Purple / Lv.6 / DP 11000 / play 10 / Mega / Data / Holy Warrior · Royal Knight
//! Digivolve: Purple Lv.5 cost 3
//! [Effect]
//!   [On Play][When Digivolving] Reveal the top 4 cards of your deck. Add 2 cards with [Lucemon] in
//!     their names or the [Royal Knight] trait among them to the hand. Trash the rest.
//!   [Your Turn] When you play another Digimon with [Lucemon] in its name or the [Royal Knight] trait,
//!     delete all of your opponent's level 4 or lower Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2332, Q2333.

use crate::card_query::catalog::bt13_087 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt13_087::GROUP_ADD_LUCEMON_RK;

use crate::decision::prompt::catalog::bt13_087::ADD_PICK;

/// "[Lucemon] in its name OR [Royal Knight] in its traits" (§A7 alias / rule-trait aware).
fn lucemon_or_rk(d: &impl CardTraits) -> bool {
    d.matches_name(&query::PRINTED_1)
        || crate::card_query::catalog::bt13_087::TRAIT_EXACT_1.matches(&d)
}

// [On Play][When Digivolving]: reveal top 4, add up to 2 [Lucemon]/RK to hand, trash the rest.
fn reveal_add_two_trash_rest(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, lucemon_or_rk);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let cap = eligible.len().min(2) as u8;
            let chosen = if cap == 0 {
                Vec::new()
            } else {
                // Q2333: add as MANY as possible (up to 2) — a forced grouped pick (min == max == cap).
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_ADD_LUCEMON_RK.clone()),
                        eligible,
                        min: cap,
                        max: cap,
                    }],
                    &ADD_PICK,
                )?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen)],
                rest: RevealRemainder::Trash,
            }]))
        },
    ))
}

// [Your Turn] when you play ANOTHER [Lucemon]/RK Digimon, delete all opp Lv≤4 Digimon.
fn when_play_another_lucemon_rk_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        if Some(iid.clone()) == ctx.self_iid.clone() {
            return false; // "another" — not this Digimon's own entry
        }
        // The just-played Digimon must have [Lucemon] in its name or the [Royal Knight] trait.
        let played_ok =
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| lucemon_or_rk(&d));
        if !played_ok {
            return false;
        }
        true
    })
}

fn when_play_another_lucemon_rk(ctx: &Ctx) -> RunResult {
    let targets = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-087",
    name: "デュナスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(10),
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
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
                "[On Play][When Digivolving] Reveal the top 4 cards of your deck. Add 2 cards with [Lucemon] in their names or the [Royal Knight] trait among them to the hand. Trash the rest.",
                "【登場時】【進化時】自分のデッキの上から4枚オープンする。その中の名称に「ルーチェモン」を含むか、特徴に「ロイヤルナイツ」を持つカード2枚を手札に加える。残りは破棄する。",
                "【登場時】【進化時】從我方卡組最上面翻開4張卡片。將其中2張名稱包含「光明獸」、或擁有「皇家騎士」特徵的卡片加入手牌。廢除其餘卡片。",
                "【登场时】【进化时】翻开我方卡组最上方的4张卡牌。将其中2张名称中包含“光明兽”或拥有“皇家骑士”特征的卡牌加入手牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play another Digimon with [Lucemon] in its name or the [Royal Knight] trait, delete all of your opponent's level 4 or lower Digimon.",
                "【自分のターン】名称に「ルーチェモン」を含むか、特徴に「ロイヤルナイツ」を持つ他の自分のデジモンが登場したとき、Lv.4以下の相手のデジモン全てを消滅させる。",
                "【我方回合】我方其他名稱包含「光明獸」、或擁有「皇家騎士」特徵的數碼寶貝登場時，消滅對方全數Lv.4以下的數碼寶貝。",
                "【我方的回合】当我方其它名称中包含“光明兽”或拥有“皇家骑士”特征的数码宝贝登场时，消灭对方所有等级不高于Lv.4的数码宝贝。",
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
                run: |ctx| reveal_add_two_trash_rest(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_two_trash_rest(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    when_play_another_lucemon_rk_trigger,
                )),
                run: |ctx| when_play_another_lucemon_rk(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LUCEMON: CardDef = CardDef {
        number: "T-LUCE",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Oppsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 12;
        g.next_iid = 50;
        g
    }

    // [On Play]: reveal 4 (2 qualifiers + 2 fillers) → add the 2 qualifiers, trash the rest.
    #[test]
    fn on_play_adds_two_qualifiers() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &RK, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["BT13-087".into()];
        // top→down: LUCE(off0), RK(off1), FILL(off2), FILL(off3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-RK".into(),
            "T-LUCE".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let pick: Vec<usize> = groups.iter().flat_map(|g| g.eligible.clone()).collect();
                    e.answer_choice(Answer::Indices(pick))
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
            c.players[0].hand.iter().any(|x| x == "T-LUCE"),
            "Lucemon added"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-RK"), "RK added");
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count() == 2,
            "fillers trashed"
        );
    }

    // [Your Turn]: playing another RK Digimon while Dynasmon is up → delete all opp Lv≤4.
    #[test]
    fn playing_another_rk_deletes_opp_le4() {
        let reg = Registry::new(vec![&CARD, &RK, &OPP3, &OPP6, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-087"])); // Dynasmon already up
        g.players[0].hand = vec!["T-RK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(20, &["T-OPP3"])); // Lv.3 — deleted
        g.players[1].battle.push(inst(21, &["T-OPP6"])); // Lv.6 — survives
        let mut e = Engine::new(g, &reg);
        // play the RK Digimon (memory enough). This fires Dynasmon's WhenPlayed reactor.
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_ne!(r, StepResult::AwaitDecision);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp Lv.3 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "opp Lv.6 survived"
        );
    }

    // box1 [When Digivolving]: digivolving into Dynasmon also reveals 4, adds the qualifiers, and
    // trashes the rest.
    #[test]
    fn when_digivolving_adds_two_qualifiers() {
        static HOST5: CardDef = CardDef {
            number: "T-HOST5",
            name: "T-HOST5",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LUCEMON, &RK, &FILLER, &HOST5]);
        let mut g = base();
        g.memory = 3; // digivolve cost 3
        g.players[0].battle.push(inst(1, &["T-HOST5"]));
        g.players[0].hand = vec!["BT13-087".into()];
        // Normal digivolve draws 1 first (§8-1-3), consuming the deck's own top (a filler); the
        // reveal-4 that follows then sees top→down: LUCE(off0), RK(off1), FILL(off2), FILL(off3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-RK".into(),
            "T-LUCE".into(),
            "T-FILL".into(),
        ];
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let pick: Vec<usize> = groups.iter().flat_map(|g| g.eligible.clone()).collect();
                    e.answer_choice(Answer::Indices(pick))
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
            c.players[0].hand.iter().any(|x| x == "T-LUCE"),
            "Lucemon added"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-RK"), "RK added");
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count() == 2,
            "fillers trashed"
        );
    }
}
