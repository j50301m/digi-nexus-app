//! BT11-022 Dracomon（ドラコモン） — Blue Digimon, Lv.3, DP 1000, play cost 3, Rookie, Data, [Dragon]/[Blue Flare].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Bebydomon]
//!         [Your Turn][Once Per Turn] When you play another Digimon with [Dramon] in its name or
//!           [Blue Flare] in its traits, ＜Draw 1＞.
//! Inherited: [Your Turn][Once Per Turn] When you play another Digimon with [Dramon] in its name or
//!           [Blue Flare] in its traits, gain 1 memory.
//! Security: (none)
//!
//! - effect[1] inherited `[Your Turn][Once Per Turn]`: same trigger → gain 1 memory.

use crate::card_query::catalog::bt11_022 as query;
use crate::cards::prelude::*;

/// "another Digimon with [Dramon] in its name OR [Blue Flare] in its traits", played by YOU on YOUR
/// turn — `iid != self_iid` enforces "another".
fn played_dramon_or_blue_flare(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller || ctx.game.turn() != ctx.controller || *iid == me {
            return false;
        }
        // 名称に「ドラモン」を含む. The English print writes the family tail lower-case inside the
        // longer names (Coredramon / Cyberdramon), which is why the old needle was "dramon" — and why
        // it also caught Indramon, whose Japanese 「インダラモン」 holds nothing of the sort.
        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
            d.matches_name(&query::PRINTED_1)
                || crate::card_query::catalog::bt11_022::TRAIT_EXACT_1.matches(&d)
        })
    })
}

fn on_play_dramon_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

fn inherited_dramon_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-022",
    name: "ドラコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Bebydomon] — bare-bracket name line.
        DigivolveReq {
            name_exact: Some("ベビドモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGON, crate::TypeTrait::BLUE_FLARE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play another Digimon with [Dramon] in its name or [Blue Flare] in its traits, ＜Draw 1＞.",
                "【自分のターン】[ターンに1回]名称に「ドラモン」を含むか特徴に「ブルーフレア」を持つ他の自分のデジモンが登場したとき、≪1ドロー≫。",
                "【我方回合】［每回合1次］我方其他名稱包含「龍獸」或擁有「Blue Flare」特徵的數碼寶貝登場時，《1抽》。",
                "【我方的回合】[每回合1次]当我方其它名称中包含“龙兽”或拥有“蓝色闪耀”特征的数码宝贝登场时，《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play another Digimon with [Dramon] in its name or [Blue Flare] in its traits, gain 1 memory.",
                "【自分のターン】[ターンに1回]名称に「ドラモン」を含むか特徴に「ブルーフレア」を持つ他の自分のデジモンが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方其他名稱包含「龍獸」或擁有「Blue Flare」特徵的數碼寶貝登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方其它名称中包含“龙兽”或拥有“蓝色闪耀”特征的数码宝贝登场时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(played_dramon_or_blue_flare)),
                run: |ctx| on_play_dramon_draw(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(played_dramon_or_blue_flare)),
                run: |ctx| inherited_dramon_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DRAMON: CardDef = CardDef {
        number: "T-DRM",
        name: "コアドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static BLUE_FLARE: CardDef = CardDef {
        number: "T-BF",
        name: "Flarething",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn bebydomon_digivolve_line_present() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[1].name_exact, Some("ベビドモン"));
        assert_eq!(CARD.digivolve[1].cost, 0);
    }

    // effect[0]: playing another [Dramon]-name Digimon draws 1.
    #[test]
    fn playing_dramon_draws_one() {
        let reg = Registry::new(vec![&CARD, &DRAMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-022"]));
        g.players[0].hand = vec!["T-DRM".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "drew 1 when a [Dramon] was played"
        );
    }

    // effect[0]: playing a [Blue Flare] trait Digimon also draws 1.
    #[test]
    fn playing_blue_flare_draws_one() {
        let reg = Registry::new(vec![&CARD, &BLUE_FLARE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-022"]));
        g.players[0].hand = vec!["T-BF".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "drew 1 when a [Blue Flare] Digimon was played"
        );
    }

    // effect[0]: a plain Digimon (no [Dramon] name, no [Blue Flare]) → no draw.
    #[test]
    fn playing_plain_digimon_no_draw() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-022"]));
        g.players[0].hand = vec!["T-PL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            !e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "no draw for a plain Digimon"
        );
    }

    static HOST22: CardDef = CardDef {
        number: "T-HOST22",
        name: "Hostmon22",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // inherited [Your Turn][OPT]: Dracomon must be BURIED for ActiveAt::Inherited to be live.
    // Playing another [Dramon]-name Digimon gains 1 memory.
    #[test]
    fn inherited_gains_memory_when_dramon_played() {
        let reg = Registry::new(vec![&CARD, &HOST22, &DRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-022", "T-HOST22"]));
        g.players[0].hand = vec!["T-DRM".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            1,
            "inherited box gained 1 memory when a [Dramon] was played"
        );
    }
}
