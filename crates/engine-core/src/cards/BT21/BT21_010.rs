//! BT21-010 Gammamon（ガンマモン） — Digimon / Red·Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Ceratopsian]/[Hero].
//! Digivolve: Red/Purple Lv.2: Cost 1 (the two single-colour OR lines, §4-24).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Gurimon]/Lv.2 w/[Hero] trait: Cost 0
//!   [Your Turn] While you have 2 or fewer security cards or 3 or more [Hero] trait Tamers with
//!     different names, this Digimon may digivolve into [Siriusmon] in the hand for a digivolution cost
//!     of 4, ignoring digivolution requirements.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: Q5210 — this card's `[Your Turn]` digivolve can be activated at the same timing as another
//!      digivolve effect.

use crate::cards::prelude::*;

/// O1 grant gate: "you have 2 or fewer security cards, OR 3 or more [Hero] trait Tamers with different
/// names". A `DigivolveGrant` condition is evaluated from `Sim::digivolve_costs` (NOT on the
/// `collect_modifiers` recursion path), so the direct board reads here are safe.
fn siriusmon_window(ctx: &PersistentCtx) -> bool {
    let p = ctx.controller;
    if ctx.game.security_len(p) <= 2 {
        return true;
    }
    // ≥3 [Hero] trait Tamers with DIFFERENT names — one representative per current-name
    // group (§2-3-1: sharing ANY current name counts once), via the in-fold shares_name.
    let mut reps: Vec<InstanceRef> = Vec::new();
    for inst in ctx.game.battle(p) {
        let hero_tamer = top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
            d.is_tamer() && crate::card_query::catalog::bt21_010::TRAIT_EXACT_1.matches(&d)
        });
        if hero_tamer && !reps.iter().any(|r| ctx.shares_name(r, &inst.iid())) {
            reps.push(inst.iid());
        }
    }
    reps.len() >= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT21-010",
    name: "ガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // "Red/Purple Lv.2: Cost 1" → two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Gurimon]: Cost 0 (exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("グリモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Hero] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["ヒーロー"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CERATOPSIAN, crate::TypeTrait::HERO],
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        into_name: "シリウスモン",
        into_pred: None,
        cost: 4,
        condition: siriusmon_window,
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::DigivolveGrant(0)],
        id: "upper-passive",
        registrations: &[],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] While you have 2 or fewer security cards or 3 or more [Hero] trait Tamers with different names, this Digimon may digivolve into [Siriusmon] in the hand for a digivolution cost of 4, ignoring digivolution requirements.",
            "【自分のターン】特徴に「ヒーロー」を持ち、名称の異なる自分のテイマーが3体以上いるか、自分のセキュリティが2枚以下の間、このデジモンは手札の「シリウスモン」に進化条件を無視して進化コスト4で進化できる。",
            "【我方回合】場上存在我方擁有「英雄」特徵、名稱不同的馴獸師3隻以上，或我方安全區卡片在2張以下時，此數碼寶貝可無視進化條件耗費進化消耗值4進化成手牌中的「天狼星獸」。",
            "【我方的回合】我方场上存在3张或更多拥有“HERO”特征且名称不同的驯兽师，或我方持有的安防卡牌不多于2张期间，此数码宝贝可以无视进化条件，支付4费用进化成手牌中的“天狼星兽”。",
        ),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SIRIUS: CardDef = CardDef {
        number: "T-SIR",
        name: "シリウスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        // A Lv.5 line a Lv.3 Gammamon could NEVER satisfy — proves "ignoring requirements".
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Grant fires at ≤2 security: a Lv.3 Gammamon jumps to the Lv.6 [Siriusmon] for exactly cost 4,
    // ignoring its printed Lv.5 line.
    #[test]
    fn grant_fires_at_low_security_ignoring_requirements() {
        let reg = Registry::new(vec![&CARD, &SIRIUS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-010"]));
        g.players[0].hand = vec!["T-SIR".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()]; // 2 ≤ 2
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            inst.stack(),
            vec!["BT21-010", "T-SIR"],
            "Siriusmon stacked via the grant"
        );
        assert_eq!(c.memory, 2, "the grant's cost 4 was paid (6 → 2)");
    }

    // No grant when neither arm holds (>2 security, no Hero Tamers): the Lv.5 line can't apply to a
    // Lv.3 → the digivolve is illegal.
    #[test]
    fn no_grant_when_conditions_fail() {
        let reg = Registry::new(vec![&CARD, &SIRIUS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-010"]));
        g.players[0].hand = vec!["T-SIR".into()];
        g.players[0].security = vec!["T-FILL".into(); 5]; // >2, no Hero Tamers
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["BT21-010"],
            "no digivolve"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-SIR".to_string()],
            "stayed in hand"
        );
    }

    #[test]
    fn digivolve_lines_are_or_split() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
    }
}
