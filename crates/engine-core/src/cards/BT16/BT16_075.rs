//! BT16-075 Cerberusmon（ケルベロモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / digivolve Purple 3 from Lv.4 /
//!   Ultimate / Vaccine / [Dark Animal].
//! [Effect] [On Play] [When Digivolving] You may return 1 Digimon card with the [Dark Animal] or
//!   [Shaman] trait from your trash to the hand.
//! [Inherited] [Your Turn] [Once Per Turn] When an effect plays one of your Digimon, 1 of your Digimon
//!   gains ＜Rush＞ for the turn.
//! [Security] (none)
//!
//! - effect[0]/[1] SAME body on `[On Play]` + `[When Digivolving]`: optional "you may return 1
//!   [Dark Animal]/[Shaman] Digimon from your trash to your hand" — a labeled yes/no gate, then a
//!   mandatory pick (`Op::MoveToHand { zone: CardZone::Trash }`); no candidate ⇒ skip.
//! - inherited `[Your Turn][OPT]` (`When::WhenPlayedByEffect`): when an effect plays one of YOUR
//!   Digimon (event `player == controller`, your turn), 1 of your Digimon (a mandatory pick — "1 of
//!   your Digimon", not "you may") gains ＜Rush＞ for the turn (`Op::GrantKeyword { Kw::Rush }`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_075::RETURN_GATE;
use crate::decision::prompt::catalog::bt16_075::RETURN_PICK;
use crate::decision::prompt::catalog::bt16_075::RUSH_PICK;

/// A Digimon card with the [Dark Animal] or [Shaman] trait (effective, alias-aware).
fn dark_animal_or_shaman(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt16_075::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt16_075::TRAIT_EXACT_2.matches(&d))
}

fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(dark_animal_or_shaman))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // "you may …" — labeled yes/no gate, offered only when a candidate exists, then a mandatory pick.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(idx, _)) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[Your Turn][OPT]` `When::WhenPlayedByEffect`: an effect played one of YOUR Digimon →
/// 1 of your Digimon gains ＜Rush＞ for the turn.
fn inherited_played_by_effect_grant_rush(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { player, .. } = play.receipt();
        if ctx.game.turn() != ctx.controller || *player != ctx.controller {
            return false; // "[Your Turn]" + "one of YOUR Digimon"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &RUSH_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Rush,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT16-075",
    name: "ケルベロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may return 1 Digimon card with the [Dark Animal] or [Shaman] trait from your trash to the hand.",
                "【登場時】【進化時】自分のトラッシュから、特徴に「魔獣型」/「神人型」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】【進化時】從我方廢卡區中，可將1張擁有「魔獸型」/「神人型」特徵的數碼寶貝卡放回手牌。",
                "【登场时】【进化时】可以从我方的废弃区中，将1张拥有“魔兽型”/“神人型”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When an effect plays one of your Digimon, 1 of your Digimon gains ＜Rush＞ for the turn.",
                "【自分のターン】[ターンに1回]効果で自分のデジモンが登場したとき、ターン終了まで、自分のデジモン1体は≪速攻≫を得る。",
                "【我方回合】［每回合1次］我方數碼寶貝因效果登場時，在回合結束前，我方1隻數碼寶貝獲得《速攻》。",
                "【我方的回合】[每回合1次]当我方的数码宝贝通过效果登场时，直到回合结束为止，我方的1只数码宝贝获得《速攻》效果。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_played_by_effect_grant_rush(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DARK_ANIMAL: CardDef = CardDef {
        number: "T-DA",
        name: "DarkAnimalmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    static SHAMAN: CardDef = CardDef {
        number: "T-SH",
        name: "シャーマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SHAMAN],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FRIEND: CardDef = CardDef {
        number: "T-FRD",
        name: "Friendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static EFFECT_PLAYER: CardDef = CardDef {
        number: "T-EFP",
        name: "Effplaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let p = ctx.controller;
                    if ctx.game.deck_len(p) == 0 {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: p,
                            zone: Zone::DeckTop,
                            index: ctx.game.deck_len(p).saturating_sub(1),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: false,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: return a [Dark Animal] Digimon from trash to hand; a [Shaman] also eligible; a
    // non-trait card is not.
    #[test]
    fn on_play_returns_trait_digimon_from_trash() {
        let reg = Registry::new(vec![&CARD, &DARK_ANIMAL, &SHAMAN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT16-075".into()];
        g.players[0].trash = vec!["T-FIL".into(), "T-DA".into(), "T-SH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // return T-DA
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DA"),
            "the [Dark Animal] Digimon returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-DA"),
            "it left the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FIL"),
            "the non-trait card stays in trash"
        );
    }

    // inherited [Your Turn][OPT]: an effect plays one of YOUR Digimon → 1 of your Digimon gains ＜Rush＞.
    #[test]
    fn inherited_grants_rush_when_effect_plays_your_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &EFFECT_PLAYER, &FRIEND]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        // p0's Cerberusmon BURIED under a Mega so its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT16-075", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-FRD"])); // a friendly to receive ＜Rush＞
        g.players[0].hand = vec!["T-EFP".into()]; // p0 plays Effplaymon → effect-plays p0's deck top
        g.players[0].deck = vec!["T-FRD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            has_keyword(c, &reg, 2, Property::Rush),
            "the chosen Digimon gained ＜Rush＞"
        );
    }

    // box1 [When Digivolving]: digivolving into Cerberusmon also offers the trash-return.
    #[test]
    fn when_digivolving_returns_trait_digimon_from_trash() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DARK_ANIMAL, &SHAMAN, &FILLER, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3; // digivolve cost 3
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"])); // digivolve target
        g.players[0].hand = vec!["BT16-075".into()];
        g.players[0].trash = vec!["T-FIL".into(), "T-DA".into(), "T-SH".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DA"),
            "the [Dark Animal] Digimon returned to hand"
        );
    }
}
