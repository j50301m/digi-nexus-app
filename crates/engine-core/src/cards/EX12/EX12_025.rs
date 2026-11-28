//! EX12-025 Gawappamon（ガワッパモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Cyborg]/[Shambala]/[SW].
//! Digivolve: Blue Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Shambala] trait: Cost 2.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [On Deletion] You may return 1 of your opponent's level 4 or lower Digimon to
//!     the hand.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.
//! [Security] (none)
//!
//! - inherited `[When Attacking][Once Per Turn]`: if ≤7 hand cards, ＜Draw 1＞ (mandatory).
//!
//! References: §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_025::BOUNCE_GATE;
use crate::decision::prompt::catalog::ex12_025::BOUNCE_PICK;

/// `[On Play][On Deletion]`: you may return 1 opponent Lv.4-or-lower Digimon to the hand.
fn gated_bounce_low_level(ctx: &ActivationCtx) -> RunResult {
    let filter = Filter::opponent_digimon().max_level(4);
    if ctx.all_digimons(filter.clone()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&BOUNCE_GATE, |ctx| {
        Ok(
            match ctx.pick_digimon_prompt(filter, false, &BOUNCE_PICK)? {
                Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
                None => Outcome::Nothing,
            },
        )
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[When Attacking][Once Per Turn]`: if ≤7 hand cards, ＜Draw 1＞ (mandatory).
fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    let hand_ok = ctx.game.hand_len(ctx.controller) <= 7;
    if !hand_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-025",
    name: "ガワッパモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.3 w/[Shambala] trait (no colour gate).
        DigivolveReq {
            level: Some(3),
            traits: &["シャンバラ"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.",
                "【アタック時】[ターン1回]自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] You may return 1 of your opponent's level 4 or lower Digimon to the hand.",
                "【登場時】【消滅時】Lv.4以下の相手のデジモン1体を手札に戻せる。",
                "【登場時】【消滅時】可將對方1隻Lv.4以下的數碼寶貝放回手牌。",
                "【登场时】【消灭时】可以将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        // The single printed box fires on BOTH windows — register the same handler twice.
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| gated_bounce_low_level(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| gated_bounce_low_level(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.5 6000 DP — beats Gawappamon in battle and is never a bounce target.
    static L5BIG: CardDef = CardDef {
        number: "T-L5B",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    // [On Play]: gate yes → the Lv.3 is bounced (the Lv.5 is not a legal target).
    #[test]
    fn on_play_gated_bounce() {
        let reg = Registry::new(vec![&CARD, &L3, &L5BIG]);
        let mut g = base_game();
        g.players[1].battle.push(inst(10, &["T-L5B"]));
        g.players[1].battle.push(inst(11, &["T-L3"]));
        g.players[0].hand = vec!["EX12-025".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![11])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.3 was bounced"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-L3"),
            "into the opponent's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 stays"
        );
    }

    // [On Deletion]: losing the battle fires the same box — the deleted Gawappamon still bounces.
    #[test]
    fn on_deletion_fires_after_losing_battle() {
        let reg = Registry::new(vec![&CARD, &L3, &L5BIG]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-025"]));
        let mut big = inst(10, &["T-L5B"]);
        big.suspended = true; // a legal attack target
        g.players[1].battle.push(big);
        g.players[1].battle.push(inst(11, &["T-L3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![11])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.is_empty(),
            "Gawappamon lost the DP battle"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX12-025"),
            "deleted to the trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "[On Deletion] bounced the Lv.3"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-L3"),
            "into the opponent's hand"
        );
    }

    // Declining the gate: nothing is returned ("you may").
    #[test]
    fn declined_gate_bounces_nothing() {
        let reg = Registry::new(vec![&CARD, &L3]);
        let mut g = base_game();
        g.players[1].battle.push(inst(11, &["T-L3"]));
        g.players[0].hand = vec!["EX12-025".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.3 stays on the field"
        );
        assert!(c.players[1].hand.is_empty(), "nothing returned");
    }

    // Box coverage: inherited [When Attacking][Once Per Turn] (effect[2]) — attacking
    // with hand ≤ 7 draws 1.
    #[test]
    fn inherited_draws_on_attack_with_small_hand() {
        let reg = Registry::new(vec![&CARD, &L5BIG]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-025", "T-L5B"])); // buried → inherited box live
        g.players[0].deck = vec!["T-L5B".into(); 3];
        g.players[1].security = vec!["T-L5B".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the inherited ＜Draw 1＞ added a card to hand"
        );
    }
}
