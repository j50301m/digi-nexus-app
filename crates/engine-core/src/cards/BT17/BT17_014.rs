//! BT17-014 Aldamon（アルダモン） — digimon / red·purple / Lv.5 / DP 8000 / play 8 / Hybrid / Variable / [Wizard].
//! Digivolve: colors red·purple; cost 4; level 4.
//! Effect: ［手札］【メイン】自分のトラッシュから、「アグニモン」と「ヴリトラモン」1枚ずつを自分の「神原拓也」1体の下に置くことで、そのテイマーを赤のLv.4のデジモンとして扱いこのカードに進化コスト3で進化する。【進化時】DP6000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【自分のターン】このデジモンが特徴に「ハイブリッド体」/「十闘士」を持つ間、このデジモンがチェックしたオプションカードの【セキュリティ】効果は発揮しない。
//! Security: (none)

use crate::card_query::catalog::bt17_014 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_014::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_014::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt17_014::HOST_PICK;

fn is_takuya(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.matches_name(&query::NAME_EXACT_TAKUYA_KANBARA)
}

/// The controller's [Takuya Kanbara] Tamers in play.
fn takuya_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| is_takuya(&d)))
        .map(|i| i.iid())
        .collect()
}

/// The first trash index whose card is a Digimon named exactly `name`, or `None`.
fn trash_idx_named(ctx: &Ctx, name: &crate::NameRef) -> Option<usize> {
    ctx.game.trash(ctx.controller).iter().position(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_card_type() == CardType::Digimon && name.matches(&d))
    })
}

/// "as if that card is a level 4 red Digimon" — the Tamer on the field is not modified; only this
/// digivolution's requirement check reads these three facts.
fn as_red_lv4() -> RequirementMode {
    crate::effect_evolution::catalog::bt17_014::SOURCE_TREATED_AS.mode()
}

/// The [Takuya Kanbara]s this card can actually digivolve onto — the engine's own line query, read
/// with the Tamer treated as a Lv.4 red Digimon, asked about the activating hand slot.
fn eligible_hosts(ctx: &Ctx) -> Vec<Iid> {
    let Some(hand_index) = ctx.activating_hand_idx() else {
        return Vec::new();
    };
    takuya_hosts(ctx)
        .into_iter()
        .filter(|host| {
            ctx.effect_digivolve_candidates(
                host,
                CardZone::Hand,
                &as_red_lv4(),
                LineScope::PrintedRequirements,
                None,
                &|_| true,
            )
            .contains(&hand_index)
        })
        .collect()
}

/// §15-8-4-4-1 condition: an Agunimon + a BurningGreymon are in trash AND a [Takuya Kanbara] this
/// card may actually digivolve onto is in play.
fn can_activate(ctx: &Ctx) -> bool {
    !eligible_hosts(ctx).is_empty()
        && trash_idx_named(
            ctx,
            &crate::card_query::catalog::bt17_014::NAME_EXACT_AGUNIMON,
        )
        .is_some()
        && trash_idx_named(
            ctx,
            &crate::card_query::catalog::bt17_014::NAME_EXACT_BURNINGGREYMON,
        )
        .is_some()
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
            first: CostTrashCard {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_AGUNIMON.matches(&d)
                },
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            second: CostTrashCard {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_BURNINGGREYMON.matches(&d)
                },
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            host: CostPlacementHost::Field {
                candidates: eligible_hosts,
                prompt: &HOST_PICK,
                auto_single: true,
            },
            host_first: true,
            include_self: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index,
                    payment: Payment::Specified(3),
                    requirements: as_red_lv4(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }
        }),
    }),
};

fn when_digivolving_delete(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// inherited `[Your Turn]`: while the carrier has the [Hybrid] or [Ten Warriors] trait, suppress the
/// [Security] effects of Option cards it checks (Q2741 — Option only). "this Digimon has the trait" =
/// the carrier's TOP card def's effective traits (Hybrid form-trait included).
fn inherited_suppress_option_security_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::bt17_014::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt17_014::TRAIT_EXACT_2.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT17-014",
    name: "アルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【進化時】DP6000以下の相手のデジモン1体を消滅させる。",
                "【進化時】消滅對方1隻DP值6000以下的數碼寶貝。",
                "【进化时】消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Main]",
                "［手札］【メイン】",
                "［手牌］【主要】",
                "[手牌]【主要】",
            )),
            text: PromptText::new(
                "[Hand] [Main] By placing 1 [Agunimon] and 1 [BurningGreymon] from your trash under 1 of your [Takuya Kanbara]s, digivolve it into this card as if that card is a level 4 red Digimon for a digivolution cost of 3.",
                "［手札］【メイン】自分のトラッシュから、「アグニモン」と「ヴリトラモン」1枚ずつを自分の「神原拓也」1体の下に置くことで、そのテイマーを赤のLv.4のデジモンとして扱いこのカードに進化コスト3で進化する。",
                "［手牌］【主要】從我方廢卡區中，將「火神獸」和「炎龍獸」各1張放置在我方1隻「神原拓也」的下面，即可將該馴獸師作為紅色Lv.4數碼寶貝耗費進化消耗值3進化成這張卡片。",
                "[手牌]【主要】可从我方的废弃区中，将1张“火神兽”和1张“炎龙兽”置于我方场上1张“神原拓也”的下方，并将该驯兽师视为Lv.4的红色数码宝贝，支付3费用进化成此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_activate)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_delete(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_suppress_option_security_condition,
            grants: &[Modifier::SuppressCheckedOptionSecurity],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Reader;

    static TAKUYA: CardDef = CardDef {
        number: "T-TK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static AGUNIMON: CardDef = CardDef {
        number: "T-AG",
        name: "アグニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BURNING: CardDef = CardDef {
        number: "T-BG",
        name: "ヴリトラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Ten Warriors] carrier that Aldamon sits UNDER as a digivolution card — "this Digimon has the
    // [Hybrid] or [Ten Warriors] trait" reads the carrier's TOP card, so the inherited grant is live.
    static TENW_TOP: CardDef = CardDef {
        number: "T-TENW",
        name: "スサノオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Hand][Main]: assemble Agunimon + BurningGreymon under Takuya, digivolve into Aldamon for cost 3,
    // then [When Digivolving] delete a ≤6000 opponent Digimon.
    #[test]
    fn hand_main_assembles_digivolves_and_deletes() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &AGUNIMON, &BURNING, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TK"]));
        g.players[0].hand = vec!["BT17-014".into()];
        g.players[0].trash = vec!["T-AG".into(), "T-BG".into()];
        g.players[0].deck = vec!["T-TK".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(20, &["T-FOE"])); // 5000 ≤6000 → deletable
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![20]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials {
                    constraints,
                    locations,
                    min,
                    ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("selected Tamer or Digimon host");
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[host], min)
                            .expect("named pair and selected host"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT17-014"),
            "Aldamon stacked onto Takuya"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-AG") && host.stack().iter().any(|x| x == "T-BG"),
            "Agunimon + BurningGreymon placed under as the cost"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem - 3,
            "paid the fixed cost 3 (Q2742)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤6000 foe was deleted"
        );
    }

    // "as if that card is a level 4 red Digimon": those three substituted facts are what satisfy
    // this card's printed Red Lv.4 line — a Tamer read as itself matches no line here. The
    // substitution belongs to this digivolution alone, so a second Takuya on the field stays a
    // Tamer that nothing may digivolve onto.
    #[test]
    fn the_tamer_is_read_as_the_named_colour_and_level() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &AGUNIMON, &BURNING]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TK"])); // the host
        g.players[0].battle.push(inst(2, &["T-TK"])); // the bystander
        g.players[0].hand = vec!["BT17-014".into(), "BT17-014".into()];
        g.players[0].trash = vec!["T-AG".into(), "T-BG".into()];
        g.players[0].deck = vec!["T-TK".into()]; // §8-1-3 draw
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials {
                    constraints,
                    locations,
                    min,
                    ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("selected Tamer or Digimon host");
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[host], min)
                            .expect("named pair and selected host"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("BT17-014"));
        assert_eq!(crate::memory_from(c, 0), before_mem - 3);
        let bystander = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("bystander");
        assert_eq!(bystander.stack(), ["T-TK"]);
        let spare = c.players[0]
            .hand
            .iter()
            .position(|x| x == "BT17-014")
            .expect("the spare copy is still in hand");
        assert!(
            !Reader::new(c, &reg).can_digivolve(0, spare, 2),
            "the Tamer on the field was not turned into a red Lv.4 Digimon"
        );
    }

    // Inherited [Your Turn]: while the carrier has [Hybrid]/[Ten Warriors] → SuppressCheckedOptionSecurity.
    #[test]
    fn inherited_suppresses_option_security_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TENW_TOP]);
        let mut g = Game::new();
        g.turn = 0; // the carrier's controller's turn → [Your Turn] active
        g.next_iid = 30;
        // Aldamon buried as a digivolution card under a [Ten Warriors] carrier (inherited box live).
        g.players[0].battle.push(inst(1, &["BT17-014", "T-TENW"]));
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 1, true);
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::SuppressCheckedOptionSecurity),
            "[Ten Warriors] carrier suppresses checked Option [Security] on its turn"
        );
    }

    // §15-7-4: declining the gate places nothing and digivolves nothing.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &AGUNIMON, &BURNING, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TK"]));
        g.players[0].hand = vec!["BT17-014".into()];
        g.players[0].trash = vec!["T-AG".into(), "T-BG".into()];
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "both cost cards stayed in the trash"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the Takuya"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the [When Digivolving] delete never happened"
        );
        assert_eq!(crate::memory_from(c, 0), 8, "no cost was paid");
    }
}
