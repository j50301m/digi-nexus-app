//! EX11-006 Flickmon（フリックモン） — Digi-Egg / White / Lv.2 / Appmon / [Flick]/[LIBERATOR]. Attribute: Tool.
//! Number: EX11-006 · Name: Flickmon · Card Type: Digi-Egg · Colour: White · Level: 2 · DP: — ·
//!   Cost: — · Attribute: Tool · Form: Appmon · Traits: [Flick]/[LIBERATOR].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [When Attacking] [Once Per Turn] This Digimon linked with [Maquinamon] may digivolve into a
//!     Digimon card with [Maquinamon] in its text in the hand with the digivolution cost reduced by 2.
//! [Security] (none)
//! Q&A: Q5793 — "[X] in its text" = a card containing the text/icon in its name, traits, effects,
//!   inherited effects, (Rule), digivolution requirements, DNA, DigiXros, burst, App Fusion, Link, or
//!   Assembly (e.g. a "[Maquinamon] in its text" card includes [ExMaquinamon] and cards that print
//!   [Maquinamon] only in their effect/digivolve/Assembly text).
//!
//! References: §2, §2-6.

use crate::card_query::catalog::ex11_006 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_006::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex11_006::DIGIVOLVE_PICK;

/// True when the battle-area `host` is "linked with [Maquinamon]" — one of its link cards is
/// named exactly [Maquinamon] (§2-3-1-2; the hand target is the wider "in its text" read).
fn host_linked_with_maquinamon(ctx: &Ctx, host: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&host) else {
        return false;
    };
    inst.link_cards(ctx.registry)
        .any(|(_, d)| query::NAME_EXACT_MAQUINAMON.matches(&d))
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "This Digimon linked with [Maquinamon]" — the host must currently carry a [Maquinamon] link.
    if !host_linked_with_maquinamon(ctx, host.clone()) {
        return Ok(Outcome::Nothing);
    }
    // Hand candidates: a "[Maquinamon] in its text" Digimon the host may digivolve into.
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &host,
            CardZone::Hand,
            &crate::effect_evolution::catalog::ex11_006::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::ex11_006::TEXT_MAQUINAMON.matches(&d)
            },
        )
        .into_iter()
        .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        // §2-3-5-2: the −2 belongs to THIS digivolution's cost, so it rides the operation and cannot
        // leak to a later digivolution when this one is barred.
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::ex11_006::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-006",
    name: "フリックモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::White],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLICK, crate::TypeTrait::LIBERATOR],
    attribute: Attribute::Tool,
    form: Form::Appmon,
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
            "[When Attacking] [Once Per Turn] This Digimon linked with [Maquinamon] may digivolve into a Digimon card with [Maquinamon] in its text in the hand with the digivolution cost reduced by 2.",
            "【アタック時】[ターンに1回]「マキナモン」をリンクしているこのデジモンを手札の「マキナモン」の記述があるデジモンカードに支払う進化コスト-2で進化できる。",
            "【攻擊時】［每回合1次］與「瑪奇納獸」連線的此數碼寶貝可以耗費進化消耗值-2進化成手牌中有記載「瑪奇納獸」的數碼寶貝卡。",
            "【攻击时】[每回合1次]可以将与“玛机那兽”链接中的此数码宝贝以需支付的进化费用-2进化成手牌中记述有“玛机那兽”的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A White Lv.4 host (over Flickmon) that may digivolve into a Lv.5 via a White Lv.4 line.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Maquinamon] link card attached to the host.
    static MAQUINAMON_LINK: CardDef = CardDef {
        number: "T-MAQ",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A NON-[Maquinamon] link card.
    static PLAIN_LINK: CardDef = CardDef {
        number: "T-PLINK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A "[Maquinamon] in its text" Lv.5 hand target (name-contains) with a White Lv.4 line (cost 4).
    static TARGET: CardDef = CardDef {
        number: "T-EXMAQ",
        name: "エクスマキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A non-[Maquinamon]-text hand Digimon with a valid White Lv.4 line (predicate miss).
    static PLAIN_TARGET: CardDef = CardDef {
        number: "T-PTGT",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX11-006");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "フリック"));
        assert_eq!(CARD.effects.len(), 1, "only the inherited box");
        assert!(matches!(CARD.effects[0].active_at, ActiveAt::Inherited));
        assert!(matches!(CARD.effects[0].when, When::WhenAttacking));
        assert!((CARD.effects[0].uses_per_turn == 1), "[Once Per Turn]");
    }

    /// A non-Digimon security card, so the check raises no §13-1-8-3 security battle.
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    /// The host (iid 1, Flickmon underneath) attacks the player with `link` attached and `hand`
    /// in hand; `script` answers the inherited box. Returns the committed board.
    fn attack_with(link: &str, hand: &str, script: &[Answer]) -> Game {
        let reg = Registry::new(vec![
            &CARD,
            &HOST,
            &MAQUINAMON_LINK,
            &PLAIN_LINK,
            &TARGET,
            &PLAIN_TARGET,
            &SEC,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-006", "T-HOST"], &[link]));
        g.players[0].hand = vec![hand.into()];
        g.players[0].deck = vec!["T-SEC".into()]; // §8-1-3 digivolve draw
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            script,
        );
        e.committed().clone()
    }

    // Host linked with [Maquinamon] → its attack may digivolve into the [Maquinamon]-text hand card
    // at −2 dv cost (printed 4 → 2 paid).
    #[test]
    fn linked_attack_digivolves_at_minus_two() {
        let c = attack_with(
            "T-MAQ",
            "T-EXMAQ",
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-EXMAQ"),
            "the host digivolved mid-attack"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-EXMAQ"),
            "it left the hand (the §8-1-3 draw put a different card there)"
        );
        assert_eq!(c.memory, 8 - 2, "the printed cost 4 reduced by 2");
    }

    // NOT linked with [Maquinamon] → the ability can't be used, so nothing is asked.
    #[test]
    fn not_maquinamon_linked_no_digivolve() {
        let c = attack_with("T-PLINK", "T-EXMAQ", &[]);
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-HOST")
        );
        assert_eq!(c.players[0].hand, vec!["T-EXMAQ".to_string()]);
    }

    // Linked with [Maquinamon] but no "[Maquinamon] in its text" hand target → skipped (no gate).
    #[test]
    fn no_maquinamon_text_target_no_offer() {
        let c = attack_with("T-MAQ", "T-PTGT", &[]);
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-HOST")
        );
        assert_eq!(c.players[0].hand, vec!["T-PTGT".to_string()]);
    }

    // The −2 rides this digivolution's own operation: when the host cannot digivolve, no
    // reduction is left on the board for a later, unrelated digivolution to collect.
    #[test]
    fn a_barred_digivolution_leaves_no_reduction_behind() {
        static RESTRICTER: CardDef = CardDef {
            number: "T-NODIGI",
            name: "Nodigimon",
            card_type: CardType::Tamer,
            colors: &[Color::White],
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Restrict {
                                iid: ctx.game.test_reference(1),
                                restriction: Restriction::Digivolve,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &HOST,
            &MAQUINAMON_LINK,
            &TARGET,
            &SEC,
            &RESTRICTER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-006", "T-HOST"], &["T-MAQ"]));
        g.players[0].battle.push(inst(2, &["T-NODIGI"], &[]));
        g.players[0].hand = vec!["T-EXMAQ".into()];
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-HOST"),
            "the restriction barred the digivolution"
        );
        assert_eq!(c.memory, 8, "nothing was paid");
        assert_eq!(
            c.next_digivolve_discount, 0,
            "no reduction is parked for a later digivolution"
        );
    }
}
