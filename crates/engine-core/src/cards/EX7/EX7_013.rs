//! EX7-013 MagnaKidmon（マグナキッドモン） — Red Digimon, Lv.6, DP 12000, play cost 12, Mega, Virus,
//!   [Dragonkin]/[Three Musketeers].
//! Digivolve: Red Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[Three Musketeers] in text: Cost 4.
//! [Effect]
//!   [On Play] [When Digivolving] You may use 1 [Three Musketeers] trait Option card from your hand
//!     without paying the cost. Then, draw cards from the top of your deck until you have 6 in your
//!     hand.
//!   [End of Your Turn] [Once Per Turn] By trashing 1 Option card from this Digimon's digivolution
//!     cards, 1 of your [Three Musketeers] trait Digimon gains ＜Security A. +1＞ for the turn, and
//!     attacks.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q3832 — the "draw until you have 6 in your hand" DRAW happens AFTER the use-Option resolves (the
//!           used Option leaves the hand first, so the draw refills to 6 from the post-use size).
//!
//! References: §15-7, §15-7-4, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_013::ATTACKER_PICK;
use crate::decision::prompt::catalog::ex7_013::TRASH_COST_PICK;
use crate::decision::prompt::catalog::ex7_013::TRASH_GATE;
use crate::decision::prompt::catalog::ex7_013::USE_OPT_PICK;

/// A [Three Musketeers] trait Option card (the free-use target).
fn musketeer_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && crate::card_query::catalog::ex7_013::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: may use 1 [3M] Option from hand free, then draw up to 6 in hand.
fn use_option_then_draw(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "you may use 1 [3M] Option from your HAND" — hand-only candidates (the text is hand-scoped).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(musketeer_option) && ctx.option_usable_free(p, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty()
        && let Some(&pos) = ctx
            .pick_from_cards_prompt(opts_of(&cands), 0, 1, &USE_OPT_PICK)?
            .first()
        && let Some((hand_index, _)) = cands.get(pos)
    {
        ops.push(Op::UseOptionFree {
            player: p,
            source: OptionUseSource::Hand(*hand_index),
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: false, // §4-22 colour still binds (only the cost is waived)
        });
    }
    // Q3832: the refill reads the hand the use left — the Option that went, and anything its own
    // effect did to the hand.
    if ops.is_empty() {
        return Ok(ops_or_nothing(draw_to_six(ctx)));
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        Ok(ops_or_nothing(draw_to_six(ctx)))
    }))
}

/// The card ids of a `(index, card)` candidate list, in order.
fn opts_of(cands: &[(usize, CardId)]) -> Vec<CardId> {
    cands.iter().map(|(_, c)| c.clone()).collect()
}

/// "draw cards from the top of your deck until you have 6 in your hand".
fn draw_to_six(ctx: &Ctx) -> Vec<Op> {
    let n = 6usize.saturating_sub(ctx.game.hand_len(ctx.controller));
    if n == 0 {
        return Vec::new();
    }
    vec![Op::Draw {
        player: ctx.controller,
        n: n as u8,
    }]
}

/// "your [Three Musketeers] trait Digimon" — the grant/attack targets.
fn musketeer_digimon(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::ex7_013::TRAIT_EXACT_1),
    )
}

/// `[End of Your Turn][Once Per Turn]`: by trashing 1 Option from THIS Digimon's dv cards, 1 of your
/// [3M] Digimon gains ＜Security A. +1＞ for the turn and attacks.
static END_OF_TURN_GRANT_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
            hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
            accept: Some(|d| d.is_option_card()),
            count: CostCardCount::Exact(1),
            prompt: &TRASH_COST_PICK,
            auto_all: true,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let targets = musketeer_digimon(ctx);
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(attacker) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &ATTACKER_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            // The grant resolves before the mandatory effect attack.
            Ok(Outcome::then_sequence(
                vec![Op::GrantKeyword {
                    targets: vec![attacker.clone()],
                    keyword: Kw::SecurityAttack(1),
                    duration: Duration::ThisTurn,
                }],
                move |_ctx, _applied| {
                    Ok(Outcome::Sequence(vec![Op::ForceAttack {
                        attacker,
                        end_of_turn: true,
                        suspend: true,
                        digimon_only: false,
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX7-013",
    name: "マグナキッドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Three Musketeers] in text: Cost 4 (`in_text`).
        DigivolveReq {
            level: Some(5),
            cost: 4,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::THREE_MUSKETEERS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may use 1 [Three Musketeers] trait Option card from your hand without paying the cost. Then, draw cards from the top of your deck until you have 6 in your hand.",
                "【登場時】【進化時】自分の手札から、特徴に「三銃士」を持つオプションカード1枚をコストを支払わずに使用できる。その後、自分の手札が6枚になるようにデッキの上からカードを引く。",
                "【登場時】【進化時】從我方手牌中，1張擁有「三槍手」特徵的行動卡不需耗費消耗值即可使用。之後，從卡組上面抽取卡片使我方手牌有6張。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用使用1张拥有“三枪手”特征的选项卡牌。此后，从卡组最上方抽取卡牌直到我方的手牌变成6张。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By trashing 1 Option card from this Digimon's digivolution cards, 1 of your [Three Musketeers] trait Digimon gains ＜Security A. +1＞ for the turn, and attacks.",
                "【自分のターン終了時】[ターンに1回]このデジモンの進化元から、オプションカード1枚を破棄することで、ターン終了まで、特徴に「三銃士」を持つ自分のデジモン1体は≪Sアタック+1≫を得て、そのデジモンでアタックする。",
                "【我方回合結束時】［每回合1次］從此數碼寶貝的進化元中，廢除1張行動卡，在回合結束前，我方1隻擁有「三槍手」特徵的數碼寶貝獲得《S攻擊+1》，並使用該數碼寶貝進行攻擊。",
                "【我方的回合结束时】[每回合1次]可丢弃此数码宝贝进化源中的1张选项卡牌，直到回合结束为止，我方1只拥有“三枪手”特征的数码宝贝获得《安防攻击+1》效果，并用该数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| use_option_then_draw(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| use_option_then_draw(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_TURN_GRANT_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static M_OPT: CardDef = CardDef {
        number: "T-MOPT",
        name: "Musketeer Option",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static M_DIGI: CardDef = CardDef {
        number: "T-MDIGI",
        name: "Musketeer Digimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static OPPMON: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    /// A plain red Lv.5: it matches only the printed cost-4 line (its name has no "Three
    /// Musketeers"), so the engine asks no `ChooseMode` before the card's own effects.
    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Redfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    /// An Option in security: it checks without opening a §13-1-8-3 battle.
    static SEC_OPT: CardDef = CardDef {
        number: "T-SOPT",
        name: "Secopt",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &M_OPT, &M_DIGI, &OPPMON, &RED5, &SEC_OPT])
    }

    // [On Play]: use a [3M] Option from hand for free, then draw to 6 (Q3832 — the used Option left
    // first, so from a 2-card hand: use 1 → 1 left → draw 5 to reach 6).
    #[test]
    fn use_option_then_draws_to_six() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX7-013".into(), "T-MOPT".into(), "T-OPP".into()];
        g.players[0].deck = vec!["T-OPP".into(); 10];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 6, "refilled to 6");
        assert_eq!(c.players[0].deck.len(), 5, "5 drawn");
        assert!(c.players[0].trash.iter().any(|x| x == "T-MOPT"));
        assert_eq!(c.memory, -2, "10 − 12; the Option itself was free");
    }

    // Declining the "you may use" still refills the hand to 6 — from the CURRENT hand size.
    #[test]
    fn declines_use_then_draws_from_current_hand() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX7-013".into(), "T-MOPT".into(), "T-OPP".into()];
        g.players[0].deck = vec!["T-OPP".into(); 10];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![])],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 6);
        assert_eq!(
            c.players[0].deck.len(),
            6,
            "only 4 drawn from a 2-card hand"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-MOPT"));
    }

    // The refill counts the hand the use really left: an Option-use lock refuses the use, so the
    // Option stays in hand and the draw stops at 6 rather than refilling as if it had gone.
    #[test]
    fn a_refused_use_still_refills_to_exactly_six() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 10;
        g.timed_option_locks.push(crate::state::TimedOptionLock(
            0,
            crate::DurationData::ThisTurn,
            None,
        )); // p0 can't use Option cards
        g.players[0].hand = vec!["EX7-013".into(), "T-MOPT".into(), "T-OPP".into()];
        g.players[0].deck = vec!["T-OPP".into(); 10];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MOPT"),
            "the lock refused the use — the Option stayed in hand"
        );
        assert_eq!(c.players[0].hand.len(), 6, "refilled to 6, not past it");
    }

    // [When Digivolving]: the same box off the printed Red-Lv.5 line.
    #[test]
    fn when_digivolving_uses_option_and_draws() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-R5"]));
        g.players[0].hand = vec!["EX7-013".into(), "T-MOPT".into()];
        g.players[0].deck = vec!["T-OPP".into(); 10];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 6);
        assert!(c.players[0].trash.iter().any(|x| x == "T-MOPT"));
    }

    // [End of Your Turn][OPT]: trash an Option from this Digimon's own digivolution cards, then
    // grant + attack.
    #[test]
    fn eot_pays_then_grants_and_attacks() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-MOPT", "EX7-013"]));
        g.players[0].battle.push(inst(2, &["T-MDIGI"]));
        g.players[1].security = vec!["T-SOPT".into(), "T-SOPT".into(), "T-SOPT".into()];
        g.players[1].deck = vec!["T-OPP".into()]; // the handover chains p1's draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            // The gate, then (the dv-Option pool has exactly one card) the attacker pick.
            &[Answer::Indices(vec![0]), Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .stack(),
            vec!["EX7-013".to_string()],
            "the digivolution Option paid the cost"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-MOPT"));
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the chosen Digimon received Security Attack +1 before its mandatory attack"
        );
    }

    // §15-7-4: trashing a digivolution Option is the player's choice — declining the labeled gate
    // keeps the Option buried and nothing attacks.
    #[test]
    fn declining_the_eot_gate_keeps_the_dv_option() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-MOPT", "EX7-013"]));
        g.players[0].battle.push(inst(2, &["T-MDIGI"]));
        g.players[1].security = vec!["T-SOPT".into(), "T-SOPT".into(), "T-SOPT".into()];
        g.players[1].deck = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && d.prompt.processing_label.as_ref() == Some(TRASH_GATE.text())
            {
                saw_gate = true;
                r = e.answer_choice(Answer::Bool(false));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the dv-Option trash cost was offered as a gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .stack(),
            vec!["T-MOPT".to_string(), "EX7-013".to_string()],
            "declined → the digivolution Option stays put"
        );
    }

    // [End of Your Turn] with no Option under this Digimon → the §15-7-2 cost is unpayable and the
    // whole clause is skipped: no pick is raised and nothing is trashed.
    #[test]
    fn eot_skips_without_dv_option() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-R5", "EX7-013"]));
        g.players[0].battle.push(inst(2, &["T-MDIGI"]));
        g.players[1].deck = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .stack(),
            vec!["T-R5".to_string(), "EX7-013".to_string()],
            "nothing was trashed"
        );
        assert!(c.players[0].trash.is_empty());
    }
}
