//! EX7-028 Piximon（ピッコロモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Data, [Fairy][NSp].
//! Digivolve: Yellow Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[NSp] trait: Cost 3.
//! [Effect]
//!   [On Deletion] You may play 1 play cost 4 or lower Digimon card that is yellow or has the [NSp]
//!     trait from your hand without paying the cost.
//! [Inherited] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the
//!   turn.
//! [Security] (none)
//! Q&A:
//!   Q3846 — the [On Deletion] play is EITHER "play cost ≤4 with the [NSp] trait" OR "play cost ≤4 and
//!     yellow" (a Digimon satisfying EITHER limb, capped at play cost 4). Modeled as one predicate:
//!     Digimon ∧ play_cost ≤ 4 ∧ (yellow ∨ [NSp]).
//!
//! - digivolve: TWO lines — (a) printed same-colour Yellow Lv.4 cost 3; and (b) the [Special
//!   Digivolution Condition] "Lv.4 w/[NSp] trait: Cost 3" (`colors: &[]`, `traits: ["NSp"]`, cost 3).
//! - effect[0] `[On Deletion]`: optional "you may play 1 play-cost-≤4 yellow-or-[NSp] Digimon from hand
//!   for free" (`play_one_card_from_zones_gated`; Q3846 predicate). Empty candidates ⇒ skipped.
//! - effect[1] inherited `[When Attacking][Once Per Turn]` (the BT1-066 idiom): when the carrier
//!   attacks, 1 opponent Digimon gets -4000 DP for the turn (mandatory if a target).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_028::DEBUFF;
use crate::decision::prompt::catalog::ex7_028::PLAY_GATE;

/// Q3846: a hand Digimon with play cost ≤4 that is yellow OR has the [NSp] trait.
fn is_le4_yellow_or_nsp(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && def.is_play_cost_at_most(4)
        && (def.printed_colors().contains(&Color::Yellow)
            || crate::card_query::catalog::ex7_028::TRAIT_EXACT_1.matches(&def))
}

/// `[On Deletion]`: may play 1 play-cost-≤4 yellow-or-[NSp] Digimon from hand for free.
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_le4_yellow_or_nsp, &PLAY_GATE)
}

/// Inherited `[When Attacking][Once Per Turn]`: 1 opponent Digimon -4000 DP for the turn.
fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -4000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-028",
    name: "ピッコロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed same-colour cost-area line: Yellow Lv.4, cost 3.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[NSp] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::NSP],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-4000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 play cost 4 or lower Digimon card that is yellow or has the [NSp] trait from your hand without paying the cost.",
                "【消滅時】自分の手札から、特徴に「NSp」を持つか黄の登場コスト4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張擁有「NSp」特徵或黃色登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“NSp”特征且登场费用不高于4的数码宝贝卡牌或登场费用不高于4的黄色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow play-cost-3 Digimon (matches on colour).
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An off-colour [NSp] play-cost-4 Digimon (matches on trait).
    static NSP4: CardDef = CardDef {
        number: "T-NSP4",
        name: "Nsp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    // An off-colour, non-[NSp], play-cost-3 Digimon (NO match).
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A yellow play-cost-5 Digimon (NO match — over the cost cap).
    static Y5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A 12000 DP attacker that deletes Piximon (7000) in battle.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // Q3846: yellow≤4 OR [NSp]≤4 qualify; off-colour non-[NSp], or over the cost cap, do NOT.
    #[test]
    fn q3846_play_predicate() {
        assert!(
            is_le4_yellow_or_nsp(LiveCard::loose(&Y3)),
            "yellow, cost 3 → ok (colour limb)"
        );
        assert!(
            is_le4_yellow_or_nsp(LiveCard::loose(&NSP4)),
            "[NSp], cost 4 → ok (trait limb)"
        );
        assert!(
            !is_le4_yellow_or_nsp(LiveCard::loose(&GREEN3)),
            "off-colour non-[NSp] → not a candidate"
        );
        assert!(
            !is_le4_yellow_or_nsp(LiveCard::loose(&Y5)),
            "yellow but cost 5 → over the ≤4 cap"
        );
    }

    // [On Deletion]: opt in → play a matching Digimon from hand for free. Piximon (7000) loses a
    // battle to a 12000 attacker, and its [On Deletion] plays the yellow cost-3 Digimon.
    #[test]
    fn on_deletion_plays_matching_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &Y3, &GREEN3, &BIG]);
        let mut g = base_game();
        g.turn = 1; // the opponent attacks into Piximon
        g.memory = -3;
        let mut victim = inst(1, &["EX7-028"]);
        victim.suspended = true; // attackable
        g.players[0].battle.push(victim);
        // Hand: [0] = the off-colour non-[NSp] (no match), [1] = the yellow cost-3 (the only candidate).
        g.players[0].hand = vec!["T-G3".into(), "T-Y3".into()];
        g.players[1].battle.push(inst(20, &["T-BIG"])); // 12000 attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Digimon(1),
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Piximon was deleted in the battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-Y3".to_string()]),
            "the yellow cost-3 Digimon was played by the [On Deletion]"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-G3".to_string()],
            "only the matching card left the hand"
        );
        assert_eq!(c.memory, -3, "played without paying the cost");
    }

    // No matching hand card → the [On Deletion] never opens its gate.
    #[test]
    fn on_deletion_offers_nothing_without_a_match() {
        let reg = Registry::new(vec![&CARD, &Y5, &GREEN3, &BIG]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        let mut victim = inst(1, &["EX7-028"]);
        victim.suspended = true;
        g.players[0].battle.push(victim);
        g.players[0].hand = vec!["T-G3".into(), "T-Y5".into()]; // wrong colour / over the cap
        g.players[1].battle.push(inst(20, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Digimon(1),
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-G3".to_string(), "T-Y5".to_string()]
        );
        assert!(c.players[0].battle.is_empty());
    }

    // Inherited [When Attacking][Once Per Turn]: 1 opponent Digimon gets -4000 DP for the turn —
    // enough to lose the very battle it was declared into (4000 → 0 is a §17 rule deletion).
    #[test]
    fn inherited_when_attacking_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &Y3, &FOE]);
        let mut g = base_game();
        // Piximon buried under a yellow Lv.3 → only its inherited box is live.
        g.players[0].battle.push(inst(1, &["EX7-028", "T-Y3"]));
        g.players[1].battle.push({
            let mut i = inst(20, &["T-FOE"]); // 4000 DP
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "-4000 DP took the 4000 defender to 0 (§17-1-3-1)"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker survives"
        );
    }
}
