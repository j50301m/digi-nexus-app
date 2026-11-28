//! EX5-052 Makuramon（マクラモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Holy Beast]/[Deva].
//! Digivolve: (none printed — played, or via effects.)
//! [Effect]
//!   [On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as
//!     the cards in your battle area or trash from your hand to an empty space in your breeding area
//!     without paying the cost.
//!   [Opponent's Turn] All of your opponent's Tamers with play costs of 2 or less can't suspend.
//! [Inherited]
//!   [Opponent's Turn] While this Digimon has the [Four Sovereigns] or [God Beast] trait, it gains
//!     ＜Blocker＞.
//! [Security] (none)
//! Q&A: (none new — box1 shares the Deva Q3632-family rulings.)

use crate::cards::prelude::*;

/// persistent[0] recipient filter: an opponent Tamer with CURRENT play cost ≤ 2 (—
/// `LiveCard::play_cost` folds `Modifier::PlayCost`; a cost-less card has NO play cost and matches
/// no bound at all — ruling 56 / Q843).
fn opp_low_cost_tamer(def: &FieldCard<'_>, _inst: CardInstanceRead<'_>) -> bool {
    def.is_tamer() && def.is_play_cost_at_most(2)
}
/// Inherited `[Opponent's Turn]`: while the carrier's active top has [Four Sovereigns] or [God
/// Beast], grant ＜Blocker＞. Static-trait read → `DpAndKeyword`.
fn inherited_four_sov_god_beast_blocker_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::ex5_052::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_052::TRAIT_EXACT_2.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX5-052",
    name: "マクラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as the cards in your battle area or trash from your hand to an empty space in your breeding area without paying the cost.",
            "【登場時】≪1ドロー≫。その後、自分の手札から、自分のバトルエリアとトラッシュに同じ名称のカードがない、特徴に「デーヴァ」を持つデジモンカード1枚を、空いている自分の育成エリアにコストを支払わずに登場できる。",
            "【登場時】《1抽》。之後，從我方手牌中，1張在我方戰鬥區和廢卡區中沒有相同名稱、擁有「十二神將」特徵的數碼寶貝卡不需耗費消耗值即可在我方育成區空位登場。",
            "【登场时】《抽1张卡》。此后，可以从我方的手牌中，不支付费用将1张与我方战斗区和废弃区中的卡牌不同名称，且拥有“十二神将”特征的数码宝贝卡牌登场到我方空闲的养成区中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                deva_draw_then_breed(ctx, &crate::card_query::catalog::ex5_052::TRAIT_EXACT_3)
            },
        },
    )],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(opp_low_cost_tamer),
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Suspend)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: inherited_four_sov_god_beast_blocker_condition,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOUR_SOV: CardDef = CardDef {
        number: "T-4SOV",
        name: "Sovereignmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::FOUR_SOVEREIGNS],
        ..CardDef::EMPTY
    };
    // A low-cost opponent Tamer (cost 2) — a restriction target.
    static TAMER_LOW: CardDef = CardDef {
        number: "T-TLO",
        name: "LowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A high-cost opponent Tamer (cost 3) — never restricted.
    static TAMER_HIGH: CardDef = CardDef {
        number: "T-THI",
        name: "HighTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A low-cost opponent Digimon (cost 2) — NOT a Tamer, so never restricted by this box.
    static FOE_LOW: CardDef = CardDef {
        number: "T-FLO",
        name: "LowFoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn cant_suspend(g: &Game, reg: &Registry, iid: crate::Iid) -> bool {
        crate::collect_modifiers(g, reg, iid).contains(&Modifier::Restrict(Restriction::Suspend))
    }

    // [Opponent's Turn]: opponent Tamers with cost ≤ 2 can't suspend; a cost-3 Tamer and a cost-2
    // opponent DIGIMON are unaffected. Revert-proof: remove persistent[0] → the ≤2 Tamer isn't
    // restricted.
    #[test]
    fn opponent_low_cost_tamers_cant_suspend_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &TAMER_LOW, &TAMER_HIGH, &FOE_LOW]);
        let mut g = Game::new();
        g.turn = 1; // [Opponent's Turn] for Makuramon's controller (p0)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-052"])); // Makuramon
        g.players[1].battle.push(inst(10, &["T-TLO"])); // opponent Tamer cost 2 → restricted
        g.players[1].battle.push(inst(11, &["T-THI"])); // opponent Tamer cost 3 → free
        g.players[1].battle.push(inst(12, &["T-FLO"])); // opponent Digimon cost 2 → free (not a Tamer)
        let mut attacker = g.clone();
        attacker.players[1].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::Permanent,
        ));
        crate::persistent_test_support::assert_attack_allowed(&attacker, &reg, 10, false);
        assert!(
            cant_suspend(&g, &reg, 10),
            "the cost-2 opponent Tamer can't suspend"
        );
        assert!(
            !cant_suspend(&g, &reg, 11),
            "the cost-3 opponent Tamer is unaffected"
        );
        assert!(
            !cant_suspend(&g, &reg, 12),
            "a cost-2 opponent Digimon is unaffected (Tamers only)"
        );
    }

    // Regression: "Tamers with a play cost of 2 or less" reads the Tamer's CURRENT play
    // cost (N2, Q2647 — a `Modifier::PlayCost` on the instance folds in). A printed-3 Tamer under a
    // −1 buff costs 2 NOW and is restricted. (The printed read saw 3 and left it free.)
    #[test]
    fn a_tamer_whose_current_cost_is_le2_cant_suspend() {
        let reg = Registry::new(vec![&CARD, &TAMER_HIGH]);
        let mut g = Game::new();
        g.turn = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-052"]));
        let mut tamer = inst(11, &["T-THI"]); // printed 3
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-1),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(tamer);
        assert!(
            cant_suspend(&g, &reg, 11),
            "the Tamer costs 3 − 1 = 2 NOW ⇒ restricted"
        );
    }

    // [Opponent's Turn]-scoped: on Makuramon's own turn the restriction is off.
    #[test]
    fn restriction_off_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TAMER_LOW]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-052"]));
        g.players[1].battle.push(inst(10, &["T-TLO"]));
        assert!(
            !cant_suspend(&g, &reg, 10),
            "[Opponent's Turn] restriction is off on your own turn"
        );
    }

    // [On Play]: draws 1 (breeding non-empty → the optional Deva breed is skipped).
    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-052".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].breeding.push(inst(9, &["T-FILL"]));
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before,
            "＜Draw 1＞ from [On Play]"
        );
    }

    // Inherited [Opponent's Turn]: a buried Makuramon under a [Four Sovereigns] top grants ＜Blocker＞.
    #[test]
    fn inherited_blocker_while_four_sovereigns_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &FOUR_SOV, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-052", "T-4SOV"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "grant while [Four Sovereigns]"
        );
        *g.players[0].battle[0].stack_mut() = vec!["EX5-052".into(), "T-FILL".into()];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no grant without [Four Sovereigns]/[God Beast]"
        );
    }
}
