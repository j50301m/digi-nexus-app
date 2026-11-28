//! BT13-021 Gaomon（ガオモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / digivolve Blue 0 from Lv.2
//! Traits: Beast · Form Rookie · Attribute Data
//! [Effect] [When Attacking][Once Per Turn] Both players draw 1 card from their decks.
//! [Inherited] [All Turns] While your opponent has 8 or more cards in their hand, this Digimon
//!   gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

fn both_draw_one(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::Draw { player: me, n: 1 },
        Op::Draw {
            player: 1 - me,
            n: 1,
        },
    ]))
}

/// [Inherited][All Turns] +1000 DP while the controller's opponent holds 8+ cards. Reads only
/// static board state (opponent hand size) → `DpAndKeyword` (no keyword/DP recursion).
fn dp_while_opp_hand_8_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    let opp_hand = pctx.game.hand_len(opp);
    opp_hand >= 8
}

pub static CARD: CardDef = CardDef {
    number: "BT13-021",
    name: "ガオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] Both players draw 1 card from their decks.",
            "【アタック時】[ターンに1回]お互いは、デッキからカードを1枚引く。",
            "【攻擊時】［每回合1次］雙方從卡組抽1張卡片。",
            "【攻击时】[每回合1次]双方各从卡组上方抽取1张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| both_draw_one(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: dp_while_opp_hand_8_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HAND: CardDef = CardDef {
        number: "T-H",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn attacking_both_players_draw_one() {
        let reg = Registry::new(vec![&CARD, &HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-021"]));
        g.players[0].deck = vec!["T-H".into(); 5];
        g.players[1].deck = vec!["T-H".into(); 5];
        let h0 = g.players[0].hand.len();
        let h1 = g.players[1].hand.len();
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
        assert_eq!(c.players[0].hand.len(), h0 + 1, "you drew 1");
        assert_eq!(c.players[1].hand.len(), h1 + 1, "opponent drew 1");
    }

    #[test]
    fn inherited_dp_while_opp_hand_8() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        // Gaomon as a digivolution card under a Lv.4 carrier (its inherited box live).
        g.players[0].battle.push(inst(1, &["BT13-021", "T-CAR"]));
        g.players[1].hand = vec!["T-H".into(); 8];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 1000,
            "+1000 while opp hand ≥ 8"
        );
        g.players[1].hand = vec!["T-H".into(); 7];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000, "no bonus below 8");
    }
}
