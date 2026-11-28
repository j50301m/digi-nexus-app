//! BT6-032 Tapirmon（バクモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Holy Beast], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When a card is removed from your security stack, trigger
//!            ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! References: Q1421.

use crate::cards::prelude::*;

fn inherited_on_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "removed from YOUR security stack"
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-032",
    name: "バクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When a card is removed from your security stack, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】［ターンに1回］自分のセキュリティが減ったとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］我方安全區卡片減少時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当我方的安防卡牌减少时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_on_security_removed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 carrier sitting OVER Tapirmon so the inherited box is live.
    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A self-trash-security Option: trash the controller's OWN security top (removes from their stack).
    fn trash_own_security(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashSecurityTop {
                player: ctx.controller,
                n: 1,
            },
        ]))
    }
    static SELF_TRASH: CardDef = CardDef {
        number: "T-STRASH",
        name: "Selftrash",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_own_security(ctx),
        })],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: removing a card from the controller's own security stack triggers the inherited
    // ＜Draw 1＞ (the carrier has Tapirmon buried). Drives a real own-security removal.
    #[test]
    fn inherited_draws_on_own_security_removed() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SELF_TRASH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["T-STRASH".into()];
        g.players[0].battle.push(inst(1, &["BT6-032", "T-CARRY"])); // Tapirmon buried under a Lv.4
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The option was used (left hand), security top removed, and the inherited ＜Draw 1＞ fired:
        // hand = (start - option used) + 1 drawn = hand_before - 1 + 1 = hand_before.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "drew 1 after the option left hand"
        );
        assert_eq!(c.players[0].security.len(), 1, "one security card removed");
    }
}
