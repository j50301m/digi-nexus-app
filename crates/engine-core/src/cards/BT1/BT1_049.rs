//! BT1-049 Labramon（ラブラモン） — Yellow Lv.3 Digimon, DP 1000, play cost 3, Rookie, [Beast], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Yellow.
//! Effect: (none)
//! Inherited: [Your Turn] When an opponent's Digimon is deleted by dropping to 0 DP, trigger
//!            ＜Draw 1＞ (Draw 1 card from your deck).
//! Security: (none)
//!
//! Inherited `When::OnAnyDeletion` (`ActiveAt::Inherited`): live while Labramon is a digivolution
//! card under a carrier. Reacts to ANOTHER Digimon's deletion, scoped by reading the
//! `Event::Deleted`: `cause == Cause::DpZero` ("by dropping to 0 DP", the §17-1-3-1 route — NOT a
//! battle loss / `[Delete]` effect), `owner != controller` (an opponent's Digimon), and
//! `game.turn() == controller` ([Your Turn]). On match, ＜Draw 1＞ for the controller.

use crate::cards::prelude::*;

/// True when the just-resolved deletion is an opponent's Digimon dropping to 0 DP on the
/// listener's own turn — the scope of Labramon's inherited trigger (mirrors ST3-01 Tokomon).
fn opponent_dropped_to_zero(ctx: &Ctx) -> bool {
    ctx.event
        .deletions()
        .iter()
        .any(|m| m.cause == Cause::DpZero && m.owner != ctx.controller)
        && ctx.game.turn() == ctx.controller
}

pub static CARD: CardDef = CardDef {
    number: "BT1-049",
    name: "ラブラモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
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
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When an opponent's Digimon is deleted by dropping to 0 DP, trigger ＜Draw 1＞ (Draw 1 card from your deck).",
            "【自分のターン】相手のデジモンがDP0になって消滅したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】對方的數碼寶貝DP值變成0後消滅時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】当对方的数码宝贝DP变为0被消灭时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if opponent_dropped_to_zero(ctx) {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                } else {
                    Ok(Outcome::Nothing)
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Yellow Lv.3 carrier (sits on top of Labramon) — also a §4-22 yellow source for the test Option.
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// Yellow Option [Main]: reduce 1 opponent Digimon by 3000 DP (drops a 3000 to 0 ⇒ a DpZero
    /// deletion).
    fn drop_to_zero(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::ModifyDp {
                    iid: ctx.game.test_reference(iid),
                    delta: -3000,
                    duration: crate::DurationData::ThisTurn,
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static DPKILL: CardDef = CardDef {
        number: "T-DPK",
        name: "DpKillmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| drop_to_zero(ctx),
        })],
        ..CardDef::EMPTY
    };
    /// Yellow Option [Main]: directly `[Delete]` 1 opponent Digimon (Cause::Effect — NOT DP→0).
    fn delete_one(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(iid),
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static EFFKILL: CardDef = CardDef {
        number: "T-EFK",
        name: "EffKillmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn draws_when_opponent_drops_to_zero_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &VICTIM, &DPKILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-049", "T-CARR"])); // Labramon under carrier
        g.players[0].hand = vec!["T-DPK".into()];
        g.players[0].deck = vec!["F-DRAW".into()];
        g.players[1].battle.push(stack_of(10, &["T-VICT"])); // 3000 victim
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].battle.len(), 0); // victim deleted (DP→0)
        assert_eq!(c.players[0].deck.len(), 0); // ＜Draw 1＞ fired
    }

    #[test]
    fn no_draw_when_opponent_deleted_by_effect_not_dp() {
        // "by dropping to 0 DP" excludes a `[Delete]` effect (Cause::Effect).
        let reg = Registry::new(vec![&CARD, &CARRIER, &VICTIM, &EFFKILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-049", "T-CARR"]));
        g.players[0].hand = vec!["T-EFK".into()];
        g.players[0].deck = vec!["F-DRAW".into()];
        g.players[1].battle.push(stack_of(10, &["T-VICT"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].battle.len(), 0); // victim deleted by effect
        assert_eq!(c.players[0].deck.len(), 1); // NO draw
    }
}
