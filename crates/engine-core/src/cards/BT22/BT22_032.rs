//! BT22-032 ShoeShoemon（シューシューモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Puppet]·[LIBERATOR].
//! Digivolve: Yellow Lv.3: Cost 2.
//! [Effect] [On Deletion] You may play 1 level 3 Digimon card with the [Puppet] trait from your hand
//!   without paying the cost.
//! [Inherited] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! - effect[0] `[On Deletion]`: the optional "you may play 1 level-3 [Puppet] Digimon from your hand
//!   without paying the cost" via `common::play_one_card_from_zones_gated` (labeled yes/no THEN pick).
//! - inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`,
//!   BT21-036 idiom): 1 opponent Digimon gets −2000 DP for the turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_032::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt22_032::PLAY_GATE;

/// "a level 3 Digimon card with the [Puppet] trait".
fn puppet_lv3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && crate::card_query::catalog::bt22_032::TRAIT_EXACT_1.matches(&d)
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], puppet_lv3, &PLAY_GATE)
}

fn inherited_debuff(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: t,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-032",
    name: "シューシューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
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
                "[On Deletion] You may play 1 level 3 Digimon card with the [Puppet] trait from your hand without paying the cost.",
                "【消滅時】自分の手札から、特徴に「パペット型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張擁有「玩偶型」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征的Lv.3数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUPPET3: CardDef = CardDef {
        number: "T-P3",
        name: "Puppet3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes iid 1 (drives ShoeShoemon's [On Deletion]).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static TOP_CARD: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    // Inherited [When Attacking][Once Per Turn] (effect index 1): attacking gives 1 opponent
    // Digimon -2000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &TOP_CARD, &PUPPET3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT22-032", "T-TOP"])); // buried under a top card
        g.players[1].battle.push(inst(10, &["T-P3"])); // reuse T-P3 (2000 DP) as the target
        g.players[1].security = vec!["T-P3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            0,
            "opponent Digimon at 2000 - 2000 = 0 for the turn"
        );
    }

    // [On Deletion]: an opponent effect deletes ShoeShoemon → play a level-3 [Puppet] from hand free.
    #[test]
    fn on_deletion_plays_puppet_lv3() {
        let reg = Registry::new(vec![&CARD, &PUPPET3, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they delete ShoeShoemon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-032"]));
        g.players[0].hand = vec!["T-P3".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "the level-3 [Puppet] Digimon was played for free on deletion"
        );
    }
}
