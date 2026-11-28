//! BT22-029 Shoemon（シューモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Puppet]·[LIBERATOR].
//! Digivolve: Yellow Lv.2: Cost 0.
//! [Effect] [On Play] [On Deletion] 1 of your Digimon with the [Puppet] trait gains ＜Blocker＞ until
//!   your opponent's turn ends.
//! [Inherited] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! - effect[0]/[1] `[On Play]` + `[On Deletion]` (two entries, one run — a play fires OnPlay, a
//!   deletion fires OnDeletion): grant 1 of your [Puppet]-trait Digimon ＜Blocker＞ (`Kw::Blocker`) until
//!   the opponent's turn ends (`until_their_turn_end`). Mandatory when a target exists.
//! - inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`,
//!   BT21-036 idiom): 1 opponent Digimon gets −2000 DP for the turn (`Op::ModifyDp`, `Duration::ThisTurn`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_029::BLOCKER_PICK;
use crate::decision::prompt::catalog::bt22_029::DEBUFF_PICK;

fn grant_puppet_blocker(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt22_029::TRAIT_EXACT_1),
        false,
        &BLOCKER_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![t],
        keyword: Kw::Blocker,
        duration: until_their_turn_end(ctx),
    }]))
}

/// Inherited `[When Attacking][Once Per Turn]`: 1 opponent Digimon gets −2000 DP for the turn.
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
    number: "BT22-029",
    name: "シューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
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
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] 1 of your Digimon with the [Puppet] trait gains ＜Blocker＞ until your opponent's turn ends.",
                "【登場時】【消滅時】相手のターン終了まで、特徴に「パペット型」を持つ自分のデジモン1体は≪ブロッカー≫を得る。",
                "【登場時】【消滅時】在對方回合結束前，我方1隻擁有「玩偶型」特徵的數碼寶貝獲得《格擋》。",
                "【登场时】【消灭时】直到对方的回合结束为止，我方1只拥有“玩偶型”特征的数码宝贝获得《阻挡者》效果。",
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
                run: |ctx| grant_puppet_blocker(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_puppet_blocker(ctx),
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

    static PUPPET: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An Option that deletes iid 1 (drives [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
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
    static TOP_CARD: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [On Deletion] (effect index 1): when Shoemon itself is deleted, a [Puppet] Digimon gains
    // ＜Blocker＞.
    #[test]
    fn on_deletion_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &PUPPET, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-029"])); // Shoemon itself (to be deleted)
        g.players[0].battle.push(inst(2, &["T-PUP"])); // the [Puppet] recipient
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![2])],
            |_| {},
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            crate::collect_modifiers(c, &reg, 2).contains(&Modifier::Keyword(Property::Blocker)),
            "the [Puppet] Digimon gained ＜Blocker＞ on Shoemon's own deletion"
        );
    }

    // Inherited [When Attacking][Once Per Turn] (effect index 2): attacking gives 1 opponent
    // Digimon -2000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &TOP_CARD, &PUPPET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT22-029", "T-TOP"])); // buried under a top card
        g.players[1].battle.push(inst(10, &["T-PUP"])); // opponent target (5000 DP)
        g.players[1].security = vec!["T-PUP".into()];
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
            3000,
            "opponent Digimon at 5000 - 2000 = 3000 for the turn"
        );
    }

    // [On Play]: a [Puppet] Digimon gains ＜Blocker＞.
    #[test]
    fn on_play_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &PUPPET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PUP"])); // a [Puppet] Digimon already in play
        g.players[0].hand = vec!["BT22-029".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 1).contains(&Modifier::Keyword(Property::Blocker)),
            "the [Puppet] Digimon gained ＜Blocker＞"
        );
    }
}
