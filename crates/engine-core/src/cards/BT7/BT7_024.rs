//! BT7-024 DaiPenmon（ダイペンモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Hybrid, [Cyborg], Variable.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [When Digivolving] For each Digimon your opponent has with no digivolution cards,
//!         ＜Draw 1＞. (Draw 1 card from your deck.)
//!         [Opponent's Turn] While a card with [Hybrid] in its traits is in this Digimon's
//!         digivolution cards, none of your opponent's level 3 Digimon can attack.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// Whether the source instance `self_iid` has a [Hybrid] card among its digivolution cards (the
/// under-stack — every stack card below the top). Static read, no-panic / recursion-safe.
fn self_has_hybrid_under(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|inst| {
        inst.under_cards(pctx.registry)
            .any(|(_, d)| crate::card_query::catalog::bt7_024::TRAIT_EXACT_1.matches(&d))
    })
}

/// `[Opponent's Turn]` while a [Hybrid] card is under THIS Digimon → its opponent's Lv.3 Digimon
/// (the recipients, via the scope predicate) can't attack. Gated by the source-stack condition here.
fn opp_lv3_cant_attack_condition(pctx: &PersistentCtx) -> bool {
    self_has_hybrid_under(pctx)
}

/// The recipient half: "your opponent's level 3 Digimon" — a field Digimon (§4-3-1) at printed Lv.3.
fn opponent_level_3(def: &FieldCard<'_>, _inst: crate::CardInstanceRead<'_>) -> bool {
    def.is_digimon() && def.is_level(3)
}

fn when_digivolving_draw(ctx: &Ctx) -> RunResult {
    // "For each Digimon your opponent has with no digivolution cards, ＜Draw 1＞."
    let n = ctx
        .all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))
        .len();
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: n as u8,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-024",
    name: "ダイペンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] For each Digimon your opponent has with no digivolution cards, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【進化時】進化元を持たない相手のデジモン1体ごとに、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【進化時】對方每有1隻未持有進化元的數碼寶貝，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【进化时】对方场上每存在1只没有进化源的数码宝贝，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_draw(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(opponent_level_3),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: opp_lv3_cant_attack_condition,
            grants: &[Modifier::Restrict(Restriction::Attack)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HYBRID_UNDER: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static FOE_LV3: CardDef = CardDef {
        number: "T-FOE3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_LV4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: draw 1 for each opponent Digimon with no digivolution cards. Two qualify
    // (one with a digivolution card does NOT) → draw 2 (plus the §8-1-3 digivolve draw).
    #[test]
    fn when_digivolving_draws_per_empty_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE_LV3, &FOE_LV4, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BASE"])); // Lv.4 blue source
        g.players[0].hand = vec!["BT7-024".into()];
        g.players[0].deck = vec!["T-BASE".into(); 5]; // §8-1-3 draw (1) + 2 draws
        g.players[1].battle.push(inst(10, &["T-FOE3"])); // no digivolution cards
        g.players[1].battle.push(inst(11, &["T-FOE4"])); // no digivolution cards
        g.players[1].battle.push(inst(12, &["T-UNDER", "T-FOE4"])); // HAS a digivolution card
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // §8-1-3 draw (1) + 2 (the two empty opponents) = 3.
        assert_eq!(e.committed().players[0].deck.len(), deck_before - 3);
    }

    // Persistent: on the OPPONENT's turn, while a [Hybrid] card is under DaiPenmon, the opponent's
    // Lv.3 Digimon can't attack; an opponent Lv.4 is unaffected.
    #[test]
    fn opponent_lv3_cant_attack_with_hybrid_under_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER, &FOE_LV3, &FOE_LV4]);
        let mut g = Game::new();
        g.turn = 1; // [Opponent's Turn] (DaiPenmon's controller is p0; p1's turn)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 20;
        // DaiPenmon (p0) over a [Hybrid] digivolution card.
        g.players[0].battle.push(inst(1, &["T-HYB", "BT7-024"]));
        g.players[1].battle.push(inst(10, &["T-FOE3"])); // opp Lv.3 → restricted
        g.players[1].battle.push(inst(11, &["T-FOE4"])); // opp Lv.4 → free
        crate::persistent_test_support::assert_attack_allowed(&g, &reg, 10, false);
        assert!(
            crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "opponent Lv.3 can't attack"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "opponent Lv.4 unaffected"
        );
    }

    // Persistent gates: (a) no [Hybrid] under DaiPenmon → no restriction; (b) on the controller's OWN
    // turn → off (it is `[Opponent's Turn]`).
    #[test]
    fn persistent_gated_by_hybrid_under_and_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &BASE, &HYBRID_UNDER, &FOE_LV3]);
        // (a) no [Hybrid] under, opponent's turn → no restriction.
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BASE", "BT7-024"])); // plain digivolution card
        g.players[1].battle.push(inst(10, &["T-FOE3"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "no [Hybrid] under ⇒ no restriction"
        );
        // (b) [Hybrid] under, but the controller's OWN turn → off.
        let mut g2 = Game::new();
        g2.turn = 0; // DaiPenmon's controller's own turn
        g2.phase = Phase::Main;
        g2.turn_count = 5;
        g2.next_iid = 20;
        g2.players[0].battle.push(inst(1, &["T-HYB", "BT7-024"]));
        g2.players[1].battle.push(inst(10, &["T-FOE3"]));
        assert!(
            !crate::collect_modifiers(&g2, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "[Opponent's Turn] gate: off on the controller's own turn"
        );
    }
}
