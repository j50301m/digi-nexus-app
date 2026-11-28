//! EX11-015 Frigimon（ユキダルモン） — Digimon / Blue·Yellow / Lv.4 / DP 6000 / play cost 5 / Champion / Vaccine /
//!   [Ice-Snow]/[LIBERATOR].
//! Digivolve: Blue/Yellow Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Ice-Snow] trait: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Suzune Kazuki] from your hand
//!     without paying the cost.
//! [Inherited Effect]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//! (no official Q&A for this card)

use crate::card_query::catalog::ex11_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_015::PLAY_SUZUNE_GATE;

/// "[Suzune Kazuki]" — the [When Digivolving] play target (name-exact, §2-3-1-2).
fn is_suzune(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: if ≤1 Tamers, you may play 1 [Suzune Kazuki] from your hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "If you have 1 or fewer Tamers" — your battle-area Tamer instances.
    let tamer_count = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_suzune, &PLAY_SUZUNE_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX11-015",
    name: "ユキダルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Blue/Yellow Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Ice-Snow] trait: Cost 2 (no colour gate).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["氷雪型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ICE_SNOW, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Suzune Kazuki] from your hand without paying the cost.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、「輝月涼音」1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「輝月涼音」不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“辉月凉音”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        // Inherited ＜Jamming＞: the top wearing a buried Frigimon can't be deleted in battles
        // against Security Digimon (§16-9).
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    static SUZUNE: CardDef = CardDef {
        number: "T-SUZ",
        name: "輝月涼音",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "SomeTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 60;
        g
    }

    // [When Digivolving] with 0 Tamers + a [Suzune Kazuki] in hand → the gate offers the free play.
    #[test]
    fn plays_suzune_when_no_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC3, &SUZUNE, &OTHER_TAMER, &TOP6]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["EX11-015".into(), "T-SUZ".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // The [Ice-Snow] Lv.3 source fits both printed lines, so the cost is chosen first
            // (mode 0 = the cheaper [Ice-Snow] special line, cost 2).
            &[
                Answer::Number(0),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-SUZ".to_string()]),
            "[Suzune Kazuki] entered the field for free"
        );
    }

    // [When Digivolving] with 2 Tamers already in play → the "≤1 Tamers" gate is closed → nothing
    // is offered at all.
    #[test]
    fn skipped_when_two_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC3, &SUZUNE, &OTHER_TAMER, &TOP6]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].battle.push(inst(3, &["T-TAM"]));
        g.players[0].hand = vec!["EX11-015".into(), "T-SUZ".into()];
        g.players[0].deck = vec!["T-S3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(0)],
        );
        assert_eq!(
            e.committed().players[0].hand,
            vec!["T-SUZ".to_string(), "T-S3".to_string()],
            "Suzune stayed in hand (plus the §8-1-3 draw)"
        );
    }

    // Inherited ＜Jamming＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_jamming() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX11-015", "T-TOP6"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
