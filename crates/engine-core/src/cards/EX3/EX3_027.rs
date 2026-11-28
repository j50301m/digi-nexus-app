//! EX3-027 Agumon（アグモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile], Vaccine, rarity C.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you play a Digimon with [Four Great Dragons] in its
//!            traits or place [Trial of the Four Great Dragons] in your battle area, ＜Draw 1＞.
//! Security: (none)
//!
//! References: §15-14-1.

use crate::cards::prelude::*;

fn four_great_dragons(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex3_027::TRAIT_EXACT_1.matches(&d)
}

/// inherited `[Your Turn][Once Per Turn]`: when the controller plays a [Four Great Dragons] Digimon OR
/// places a [Trial of the Four Great Dragons] in their battle area, draw 1.
fn on_fgd_or_trial_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false; // [Your Turn]
    }
    let fires = match ctx.event.clone() {
        // "when YOU play a Digimon with [Four Great Dragons] in its traits" (AnyPlayed is Digimon-gated).
        Event::CardsPlayed { .. } => ctx.event.digimon_plays().any(|play| {
            play.player == ctx.controller
                && top_card_def(ctx.game, ctx.registry, play.iid.clone())
                    .is_some_and(|d| four_great_dragons(&d))
        }),
        // "or place [Trial of the Four Great Dragons] in your battle area".
        Event::OptionPlacedInBattle { iid, owner } => {
            owner == ctx.controller
                && top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                    d.matches_name(&crate::card_query::catalog::ex3_027::NAME_EXACT_1)
                })
        }
        _ => return false,
    };
    if !fires {
        return false;
    }
    true
}

fn on_fgd_or_trial(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-027",
    name: "アグモン",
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
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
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
            "[Your Turn][Once Per Turn] When you play a Digimon with [Four Great Dragons] in its traits or place [Trial of the Four Great Dragons] in your battle area, ＜Draw 1＞.",
            "【自分のターン】［ターンに1回］特徴に「四大竜」を持つ自分のデジモンが登場したときか、自分の「四大竜の試練」がバトルエリアに置かれたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方擁有「四大龍」特徵的數碼寶貝登場時，或我方的「四大龍的試煉」放置在戰鬥區時，《1抽》。",
            "【我方的回合】[每回合1次]当我方拥有“四大龙”特征的数码宝贝登场时，或当我方的“四大龙的试炼”置于战斗区时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayedOrOptionPlacedInBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(on_fgd_or_trial_trigger)),
            run: |ctx| on_fgd_or_trial(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FGD: CardDef = CardDef {
        number: "T-FGD",
        name: "ゴッドドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[
            crate::TypeTrait::HOLY_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MARKER: CardDef = CardDef {
        number: "T-MARK",
        name: "Markermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A minimal [Trial of the Four Great Dragons] fixture whose [Main] just places itself in battle
    // (no draw) — so the only draw observed is Agumon's inherited box.
    static TRIAL_CARD: CardDef = CardDef {
        number: "T-TRIAL",
        name: "四大竜の試練",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::FOUR_GREAT_DRAGONS],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisOptionInBattle,
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited box fires on YOUR [Four Great Dragons] Digimon play → ＜Draw 1＞ (the marker on top of
    // the deck reaches the hand).
    #[test]
    fn draws_on_fgd_digimon_play() {
        let reg = Registry::new(vec![&CARD, &TOP, &FGD, &MARKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-027", "T-TOP"])); // Agumon buried → inherited box live
        g.players[0].hand = vec!["T-FGD".into()];
        g.players[0].deck = vec!["T-MARK".into()]; // the ＜Draw 1＞ pull
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MARK".to_string()),
            "playing a [Four Great Dragons] Digimon drew 1"
        );
    }

    // A NON-[Four Great Dragons] Digimon play does NOT draw.
    #[test]
    fn no_draw_on_non_fgd_play() {
        let reg = Registry::new(vec![&CARD, &TOP, &PLAIN, &MARKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-027", "T-TOP"]));
        g.players[0].hand = vec!["T-PLN".into()];
        g.players[0].deck = vec!["T-MARK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            !e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MARK".to_string()),
            "a non-[Four Great Dragons] play does not draw"
        );
    }

    // Inherited box fires on placing YOUR [Trial of the Four Great Dragons] → ＜Draw 1＞.
    #[test]
    fn draws_on_trial_placement() {
        let reg = Registry::new(vec![&CARD, &TOP, &TRIAL_CARD, &MARKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-027", "T-TOP"]));
        g.players[0].hand = vec!["T-TRIAL".into()];
        g.players[0].deck = vec!["T-MARK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TRIAL")),
            "the [Trial] was placed in the battle area"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MARK".to_string()),
            "placing a [Trial] drew 1"
        );
    }

    // [Once Per Turn]: the SHARED M1 key means a FGD play draws, and a Trial placement the SAME turn
    // does NOT draw again.
    #[test]
    fn once_per_turn_across_both_events() {
        let reg = Registry::new(vec![&CARD, &TOP, &FGD, &TRIAL_CARD, &MARKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-027", "T-TOP"]));
        g.players[0].hand = vec!["T-FGD".into(), "T-TRIAL".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-MARK".into()]; // T-MARK is the FIRST draw (deck top)
        let mut e = Engine::new(g, &reg);
        // First: play the FGD Digimon → draws T-MARK (the deck top).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MARK".to_string()),
            "the FGD play drew (1st)"
        );
        let deck_after_first = e.committed().players[0].deck.len();
        // Then: place the [Trial] the SAME turn → the OPT key is spent, so NO second draw.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].deck.len(),
            deck_after_first,
            "[Once Per Turn]: the Trial placement draws nothing (key already spent by the FGD play)"
        );
    }
}
