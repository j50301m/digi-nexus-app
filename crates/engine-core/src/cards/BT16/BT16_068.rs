//! BT16-068 Dobermon（ドーベルモン） — Digimon / Purple / Lv.4 / DP 4000 / play 4 / digivolve Purple 2 from Lv.3 /
//!   Champion / Vaccine / [Dark Animal].
//! [Effect] [On Play] [When Digivolving] 1 of your Digimon gains ＜Blocker＞ until the end of your
//!   opponent's turn.
//! [Inherited] [Your Turn] [Once Per Turn] When an effect plays one of your Digimon, ＜Draw 1＞.
//! [Security] (none)
//!
//! - effect[0]/[1] SAME body on `[On Play]` + `[When Digivolving]`: a mandatory pick of 1 of the
//!   controller's Digimon → grant ＜Blocker＞ (`Op::GrantKeyword { Kw::Blocker }`) until the end of the
//!   opponent's turn (`until_their_turn_end`). The host carrying this box is itself a valid target.
//! - inherited `[Your Turn][OPT]` (`When::WhenPlayedByEffect`): when an effect plays one of YOUR
//!   Digimon (event `player == controller`, your turn), ＜Draw 1＞. The broadcast `Event::PlayedByEffect`
//!   is fired only for Digimon plays (Tamers use `WhenTamerPlayed`), so no card-type re-check needed.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_068::BLOCKER_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BLOCKER_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// inherited `[Your Turn][OPT]` `When::WhenPlayedByEffect`: an effect played one of YOUR Digimon →
/// ＜Draw 1＞.
fn inherited_played_by_effect_draw(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { player, .. } = play.receipt();
        // "[Your Turn]" + "one of YOUR Digimon" — the played Digimon must be the controller's, on their turn.
        if ctx.game.turn() != ctx.controller || *player != ctx.controller {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-068",
    name: "ドーベルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[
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
                "[Your Turn] [Once Per Turn] When an effect plays one of your Digimon, ＜Draw 1＞.",
                "【自分のターン】[ターンに1回]効果で自分のデジモンが登場したとき、≪1ドロー≫。",
                "【我方回合】［每回合1次］我方數碼寶貝因效果登場時，《1抽》。",
                "【我方的回合】[每回合1次]当我方的数码宝贝通过效果登场时，《抽1张卡》。",
            ),
        },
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
                "[On Play] [When Digivolving] 1 of your Digimon gains ＜Blocker＞ until the end of your opponent's turn.",
                "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫を得る。",
                "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝獲得《格擋》。",
                "【登场时】【进化时】直到对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》效果。",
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
                run: |ctx| inherited_played_by_effect_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FRIEND: CardDef = CardDef {
        number: "T-FRD",
        name: "Friendmon",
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
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An own Digimon whose [On Play] effect-plays one of YOUR Digimon (deck top onto your field).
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

    // [On Play]: 1 of your Digimon gains ＜Blocker＞ until end of opponent's turn.
    #[test]
    fn on_play_grants_blocker_until_opponent_turn_end() {
        let reg = Registry::new(vec![&CARD, &FRIEND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-068".into()];
        g.players[0].battle.push(inst(2, &["T-FRD"]));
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
            has_keyword(c, &reg, 2, Property::Blocker),
            "the chosen Digimon gained ＜Blocker＞"
        );
    }

    // inherited [Your Turn][OPT]: an effect plays one of YOUR Digimon → ＜Draw 1＞.
    #[test]
    fn inherited_draws_when_effect_plays_your_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &EFFECT_PLAYER, &FRIEND]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // p0's Dobermon BURIED under a Champion so its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT16-068", "T-HOST"]));
        g.players[0].hand = vec!["T-EFP".into()]; // p0 plays Effplaymon → effect-plays p0's deck top
        g.players[0].deck = vec!["T-FRD".into(), "T-FRD".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // Started with 1 hand card (Effplaymon, -1 played), the effect played 1 deck card (no hand
        // change), then the inherited ＜Draw 1＞ added 1 → net hand = hand_before - 1 (played) + 1 (drew).
        assert_eq!(
            c.players[0].hand.len(),
            hand_before - 1 + 1,
            "inherited ＜Draw 1＞ fired"
        );
    }

    // box1 [When Digivolving]: digivolving into Dobermon also grants ＜Blocker＞ to a chosen ally.
    #[test]
    fn when_digivolving_grants_blocker() {
        static SRC3: CardDef = CardDef {
            number: "T-S3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FRIEND, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2; // digivolve cost 2
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].battle.push(inst(2, &["T-FRD"]));
        g.players[0].hand = vec!["BT16-068".into()];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            has_keyword(e.committed(), &reg, 2, Property::Blocker),
            "the chosen Digimon gained ＜Blocker＞"
        );
    }
}
