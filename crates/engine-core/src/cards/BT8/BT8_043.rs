//! BT8-043 Cherubimon（ケルビモン） — Yellow Digimon, Lv.6, DP 12000, play cost 11, Mega,
//! [Cherub]/[Three Great Angels], Vaccine.
//! Digivolve: Yellow/Purple Lv.5: Cost 4.
//! Effect: When you would play this card from your hand, you may delete 1 of your purple [Cherubimon]
//!         to reduce this card's play cost by 8.
//!         [On Play][When Digivolving] For each Tamer you have in play, activate the effect below.
//!         ・1 of your opponent's Digimon gets ＜Security Attack -2＞ until the end of your
//!           opponent's next turn. (This Digimon checks 2 fewer security cards.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1730, Q1731, §2-3-1-2, §8-1-2-1.

use crate::card_query::catalog::bt8_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_043::SAC_CHERUBIMON;
use crate::decision::prompt::catalog::bt8_043::SEC_ATTACK_PICK;

/// "your purple [Cherubimon]" — a battle-area Digimon whose printed colours include purple and whose
/// name is [Cherubimon] (§2-3-1-2 exact name, alias-aware). The exact-name view excludes
/// "Cherubimon X" etc.
fn purple_cherubimon(d: &impl CardFacts) -> bool {
    d.has_color(Color::Purple) && d.matches_name(&query::NAME_EXACT_CHERUBIMON)
}

// effect[0]: when THIS card would be played, optionally delete a purple [Cherubimon] to reduce cost.
static WOULD_BE_PLAYED_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SAC_CHERUBIMON),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| {
            ctx.all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| purple_cherubimon(&d))
                })
                .collect()
        },
        read: None,
        prompt: &SAC_CHERUBIMON,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(8)),
});

/// N = the CONTROLLER's Tamers in play.
fn your_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count()
}

// Q1730–Q1731: separate activations may choose different targets within one timing.
fn per_tamer_security_attack_down(ctx: &Ctx) -> RunResult {
    repeat_security_attack_down(ctx, your_tamer_count(ctx))
}

fn repeat_security_attack_down(ctx: &Ctx, remaining: usize) -> RunResult {
    if remaining == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_ATTACK_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let ops = vec![Op::GrantKeyword {
        targets: vec![iid],
        keyword: Kw::SecurityAttack(-2),
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }];
    if remaining == 1 {
        return Ok(Outcome::Sequence(ops));
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        repeat_security_attack_down(ctx, remaining - 1)
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-043",
    name: "ケルビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    // oracle: "YellowPurple 4 from Lv.5" — a Lv.5 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::CHERUB,
        crate::TypeTrait::THREE_GREAT_ANGELS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] For each Tamer you have in play, activate the effect below.・1 of your opponent's Digimon gets ＜Security Attack -2＞ until the end of your opponent's next turn. (This Digimon checks 2 fewer security cards.)",
                "【登場時】【進化時】自分のテイマー1体ごとに以下の効果を発揮する。・次の相手のターン終了時まで、相手のデジモン1体に≪セキュリティアタック-2≫（このデジモンがチェックするセキュリティの枚数-2）を与える。",
                "【登場時】【進化時】每有1隻我方的馴獸師即發揮以下的效果。・在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-2》（此數碼寶貝進行確認安全區的張數-2）。",
                "【登场时】【进化时】我方的场上每存在1张驯兽师，发动1次以下效果。\n・直到下个对方的回合结束时为止，给与对方的1只数码宝贝《安防攻击-2》（此数码宝贝判定安防卡牌的张数-2）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you would play this card from your hand, you may delete 1 of your purple [Cherubimon] to reduce this card's play cost by 8.",
                "手札のこのカードを登場させるとき、紫の自分の「ケルビモン」1体を消滅させることで、支払う登場コスト-8。",
                "使手牌中這張卡片登場時，消滅我方1隻紫色的「基路比獸」，耗費登場消耗值-8。",
                "当从手牌中登场此卡牌时，可消灭我方1只紫色的“智天使兽”，并使需支付的费用-8。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_PLAYED_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| per_tamer_security_attack_down(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| per_tamer_security_attack_down(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple [Cherubimon] — the cost-reduction sacrifice.
    static PURPLE_CHERUB: CardDef = CardDef {
        number: "T-PCHR",
        name: "ケルビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YELLOW5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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

    fn sec_attack(g: &Game, reg: &Registry, iid: crate::Iid) -> i32 {
        crate::collect_modifiers(g, reg, iid)
            .iter()
            .filter_map(|m| match m {
                Modifier::Keyword(Property::SecurityAttack(v)) => Some(*v),
                _ => None,
            })
            .sum()
    }

    // WouldBePlayed: delete a purple [Cherubimon] → play cost 11 − 8 = 3. Then [On Play] with 1
    // Tamer grants 1 opponent Digimon ＜Security Attack -2＞.
    #[test]
    fn would_be_played_reduces_by_8_then_on_play_debuffs_per_tamer() {
        let reg = Registry::new(vec![&CARD, &PURPLE_CHERUB, &TAMER, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 11;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PCHR"])); // the sacrifice
        g.players[0].battle.push(inst(2, &["T-TAM"])); // 1 Tamer
        g.players[0].hand = vec!["BT8-043".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // The reduce gate yes/no.
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(SAC_CHERUBIMON.text().clone())
        );
        r = e.answer_choice(Answer::Iids(vec![1]));
        // The sacrifice pick (sole purple Cherubimon).
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![1]));
        // The [On Play] per-Tamer pick (1 Tamer → 1 pick).
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(SEC_ATTACK_PICK.text().clone())
        );
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(start - crate::memory_from(c, 0), 3, "11 − 8 = 3 paid");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the purple Cherubimon was deleted"
        );
        assert_eq!(
            sec_attack(c, &reg, 10),
            -2,
            "the foe has ＜Security Attack -2＞"
        );
    }

    // Q1730: with 2 Tamers, two activations targeting DIFFERENT opponent Digimon. Q1731: one timing.
    #[test]
    fn two_tamers_grant_two_different_targets_q1730() {
        let reg = Registry::new(vec![&CARD, &PURPLE_CHERUB, &TAMER, &YELLOW5, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        // Digivolve path (no WouldBePlayed window): a yellow/purple Lv.5 base under Cherubimon.
        g.players[0].battle.push(inst(1, &["T-Y5"])); // Lv.5 base to digivolve from
        g.players[0].battle.push(inst(2, &["T-TAM"])); // Tamer 1
        g.players[0].battle.push(inst(3, &["T-TAM"])); // Tamer 2
        g.players[0].hand = vec!["BT8-043".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        // Digivolve (cost 4) → [When Digivolving] loops twice (2 Tamers).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10])); // activation 1 → foe 10
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![11])); // activation 2 → DIFFERENT foe 11 (Q1730)
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(sec_attack(c, &reg, 10), -2);
        assert_eq!(
            sec_attack(c, &reg, 11),
            -2,
            "a different target per Tamer (Q1730)"
        );
    }

    // No Tamers → the [On Play] loop is a no-op (still played, just no debuff).
    #[test]
    fn no_tamers_no_debuff() {
        let reg = Registry::new(vec![&CARD, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 11;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT8-043".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        // No purple Cherubimon → no reduce gate; no Tamer → no debuff pick.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            sec_attack(e.committed(), &reg, 10),
            0,
            "no Tamer → no ＜Security Attack -2＞"
        );
    }

    // Regression: "your purple [Cherubimon]" is the Digimon's CURRENT colour. A
    // printed-yellow Cherubimon (this very card) an effect made purple (§2-2 gained colour,
    // Q1728) IS a purple [Cherubimon] — the sacrifice is offered and the cost drops by 8. (The
    // printed read answered "yellow" and charged the full 11.)
    #[test]
    fn sacrifice_offered_for_a_cherubimon_that_is_purple_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 11;
        g.next_iid = 50;
        let mut cherub = inst(1, &["BT8-043"]); // printed YELLOW [Cherubimon]
        cherub.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Purple),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(cherub);
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].hand = vec!["BT8-043".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![1]),
                Answer::Iids(vec![1]),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            start - crate::memory_from(c, 0),
            3,
            "the Cherubimon is purple NOW ⇒ sacrificed ⇒ 11 − 8 = 3 paid"
        );
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
    }

    #[test]
    fn sacrifice_predicate_requires_purple_and_exact_name() {
        assert!(purple_cherubimon(&PURPLE_CHERUB));
        assert!(
            !purple_cherubimon(&CARD),
            "Cherubimon itself is YELLOW, not purple"
        );
        assert!(!purple_cherubimon(&FOE), "wrong name");
    }
}
