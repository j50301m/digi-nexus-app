//! BT9-003 Tokomon (X Antibody)（トコモンX抗体） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser]/[X Antibody].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When a card is added to your security stack, 1 of your
//!            opponent's Digimon gets -1000 DP for the turn.
//! Security: (none)
//!
//! A Digi-Egg's printed effect IS its inherited effect (`ActiveAt::Inherited`). M2
//! (`When::CardAddedToSecurity`): on the controller's own turn, the first time per turn a card is
//! added to the controller's security stack (Q1796 — even when the SAME effect first lost a security
//! card then added one, since a card WAS added), one opponent Digimon gets -1000 DP for the turn.
//! Mandatory single target (no "you may") → a labeled pick; no opponent Digimon ⇒ nothing. Fires
//! once per turn via `[Once Per Turn]`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_003::DEBUFF_PICK;

fn card_added_debuff(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon → nothing
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -1000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-003",
    name: "トコモンX抗体",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When a card is added to your security stack, 1 of your opponent's Digimon gets -1000 DP for the turn.",
            "【自分のターン】[ターンに1回]自分のセキュリティが増えたとき、このターンの間、相手のデジモン1体をDP-1000。",
            "【我方回合】［每回合1次］我方安全區卡片增加時，在這個回合，對方1隻數碼寶貝的DP值-1000。",
            "【我方的回合】[每回合1次]当我方的安防卡牌增加时，本回合中，对方1只数码宝贝的DP-1000。",
        ),
    }],
    effects: &[Effect::new(
        When::CardAddedToSecurity,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| card_added_debuff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.3 carrier so Tokomon's inherited box is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A yellow Option whose [Main] does ＜Recovery 1＞ — adds a card to the controller's security.
    static RECOVERY_OPT: CardDef = CardDef {
        number: "T-REC",
        name: "Recmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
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

    // Inherited [Your Turn]: ＜Recovery＞ adds a card to my security → an opponent Digimon -1000.
    #[test]
    fn inherited_debuff_on_security_add() {
        let reg = Registry::new(vec![&CARD, &TOP, &RECOVERY_OPT, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT9-003", "T-TOP"])); // §4-22 yellow source + carrier
        g.players[0].hand = vec!["T-REC".into()];
        g.players[0].deck = vec!["T-TOP".into(); 2]; // ＜Recovery＞ source
        g.players[1].battle.push(inst(10, &["T-FOE"]));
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "the opponent Digimon is a candidate");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "＜Recovery＞ added a card");
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000 - 1000,
            "opponent Digimon -1000 for the turn"
        );
    }
}
