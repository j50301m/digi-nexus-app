//! EX8-020 Dolphmon（ルカモン） — Digimon / Blue / Lv.4 / DP 4000 / play cost 4 / Champion / Vaccine /
//!   [Sea Animal]/[DS].
//! Digivolve: Blue Lv.3: Cost 1.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DS] trait: Cost 1.
//! [Effect] (no printed main effect)
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞.
//! [Security] (none)
//!
//! - digivolve: printed Blue Lv.3 cost 1 line PLUS the trait line "Lv.3 w/[DS] trait: Cost 1"
//!   (trait-scoped, no colour gate — ST24-02 idiom).
//! - the ONLY effect is inherited `[When Attacking][Once Per Turn]`: if ≤7 hand cards, ＜Draw 1＞
//!   (mandatory, no gate); reads the LIVE hand at activation (§15-8-3-9). ST24-02 idiom.

use crate::cards::prelude::*;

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
    number: "EX8-020",
    name: "ルカモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 1,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SEA_ANIMAL, crate::TypeTrait::DS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞.",
            "【アタック時】[ターンに1回]自分の手札が7枚以下なら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》。",
            "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_attack_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.3 [DS] — satisfies ONLY the trait line (not the blue colour line).
    static DS3: CardDef = CardDef {
        number: "T-DS3",
        name: "Dsthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A blue Lv.5 carrier for the inherited box.
    static B5: CardDef = CardDef {
        number: "T-B5",
        name: "Bluefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g
    }

    // The [Special Digivolution Condition] trait line: a YELLOW Lv.3 [DS] digivolves in for cost 1.
    #[test]
    fn digivolves_via_ds_trait_line() {
        let reg = Registry::new(vec![&CARD, &DS3]);
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["T-DS3"])];
        g.players[0].hand = vec!["EX8-020".into()];
        g.players[0].deck = vec!["T-DS3".into(); 2];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 20);
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-DS3", "EX8-020"]);
        assert_eq!(
            crate::memory_from(c, 0),
            before - 1,
            "the [DS] trait line costs 1"
        );
    }

    // Inherited [When Attacking][OPT]: hand ≤7 → mandatory draw.
    #[test]
    fn inherited_draws_when_hand_small() {
        let reg = Registry::new(vec![&CARD, &B5, &FILL]);
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["EX8-020", "T-B5"])];
        g.players[0].hand = vec!["T-FILL".into(); 3];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 4, "drew 1 (3 + 1)");
    }

    // Inherited: 8+ cards → no draw.
    #[test]
    fn inherited_no_draw_with_big_hand() {
        let reg = Registry::new(vec![&CARD, &B5, &FILL]);
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["EX8-020", "T-B5"])];
        g.players[0].hand = vec!["T-FILL".into(); 8];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 8, "no draw at 8 cards");
    }
}
