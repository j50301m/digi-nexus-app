//! BT19-089 Red Card（レッドカード） — Red Option, play cost 2.
//! Effect: While your opponent has a white Digimon or Tamer, you may ignore this card's color
//!           requirements.
//!         [Main] Until the end of your opponent's turn, 1 of your Digimon is unaffected by your
//!           opponent's Option cards and its DP can't be reduced.
//! Inherited: (none)
//! Security: [Security] Add this card to the hand.
//! Q&A: Q3158 — choosing a Digimon whose DP is currently reduced makes its DP no longer reduced (it
//!   returns to the unreduced value).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_089::GRANT_PICK;

/// `color_waiver`: while the OPPONENT has a white Digimon or Tamer in play.
fn opp_has_white(pctx: &PersistentCtx) -> bool {
    let opp = if pctx.controller == 0 { 1 } else { 0 };
    controls_field_card(pctx.game, pctx.registry, opp, |d| {
        (d.is_digimon() || d.is_tamer()) && d.has_color(Color::White)
    })
}

fn main_grant(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantImmunity {
            targets: vec![iid.clone()],
            immunity: Immunity::OpponentOptionEffects,
            duration: duration.clone(),
        },
        Op::GrantImmunity {
            targets: vec![iid],
            immunity: Immunity::DpReduction,
            duration,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-089",
    name: "レッドカード",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    color_waiver: Some(opp_has_white),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to the hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Until the end of your opponent's turn, 1 of your Digimon is unaffected by your opponent's Option cards and its DP can't be reduced.",
                "【メイン】相手のターン終了まで、自分のデジモン1体は相手のオプションカードの効果を受けず、DPをマイナスされない。",
                "【主要】在對方回合結束前，我方1隻數碼寶貝不受對方行動卡的效果影響、不會減少DP值。",
                "【主要】直到对方的回合结束为止，我方1只数码宝贝不受到对方选项卡牌的效果影响，且DP不会减少。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WHITE_DGM: CardDef = CardDef {
        number: "T-WHT",
        name: "Whitemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: grant BOTH Option-immunity and DP-reduction-immunity to the chosen Digimon.
    #[test]
    fn main_grants_option_and_dp_reduction_immunity() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-MINE"));
        g.players[0].hand = vec!["BT19-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentOptionEffects)),
            "unaffected by opponent's Options granted"
        );
        assert!(
            mods.contains(&Modifier::Immune(Immunity::DpReduction)),
            "DP-can't-be-reduced granted"
        );
    }

    // Colour waiver: with an opponent's white Digimon (and NO red source of your own) Red Card is usable.
    #[test]
    fn color_waived_when_opponent_has_white() {
        let reg = Registry::new(vec![&CARD, &WHITE_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-089".into()]; // no red source of your own
        g.players[1].battle.push(inst(10, "T-WHT")); // opponent's white Digimon
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_use_option(0, 0),
            "colour requirement waived by the opponent's white Digimon"
        );
    }

    // Q1728: gained colors count for the color waiver.
    #[test]
    fn color_waived_when_an_opponent_card_is_white_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-089".into()];
        let mut opp = inst(10, "T-BLUE"); // printed BLUE
        opp.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::White),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(opp);
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_use_option(0, 0),
            "the opponent's Digimon is white NOW ⇒ the colour requirement is waived"
        );
    }

    // Without an opponent white card AND without your own red source, Red Card can't be used.
    #[test]
    fn not_usable_without_white_or_red() {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-089".into()];
        g.players[1].battle.push(inst(10, "T-BLUE")); // opponent blue, not white
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            !sim.can_use_option(0, 0),
            "no opponent white + no own red source ⇒ unusable"
        );
    }

    // [Security]: the checked Red Card is added to its owner's hand.
    #[test]
    fn security_adds_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-MINE")); // p1 attacker
        g.players[0].security = vec!["BT19-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT19-089".to_string()),
            "Red Card added to its owner's hand"
        );
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "BT19-089"),
            "Red Card no longer in security"
        );
    }
}
