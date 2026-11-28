//! EX10-045 Tuwarmon（ツワーモン） — Digimon / Purple·Black / Lv.4 / DP 7000 / play 7 / Champion / Virus /
//!   [Mutant]/[Bagra Army].
//! Digivolve: Purple·Black Lv.3: Cost 3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Damemon]: Cost 1
//!   ＜Rush＞ ＜Collision＞
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing any 1 digivolution card
//!     of your [Bagra Army] trait Digimon, 1 of your [Bagra Army] trait Digimon gains ＜Blocker＞ and
//!     ＜Retaliation＞ until your opponent's turn ends.
//!   [On Deletion] ＜Save＞
//!   [Special Play Condition] DigiXros -2: [Damemon]×[ChuuChuumon]
//! [Inherited]
//!   When effects trash this card from a [Bagra Army] trait Digimon's digivolution cards, ＜Draw 1＞.
//! [Security] (none)
//!
//! - The inherited trigger checks the original host traits captured before trashing.
//!
//! References: Q2965, §15-7, §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_045::COST_GATE;
use crate::decision::prompt::catalog::ex10_045::COST_PICK;
use crate::decision::prompt::catalog::ex10_045::GRANT_PICK;

/// A card with the [Bagra Army] trait.
fn bagra_army(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex10_045::TRAIT_EXACT_1.matches(&d)
}

/// Grantee = your field Digimon with the [Bagra Army] trait (effective).
fn grantees(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| bagra_army(&d)))
        .collect()
}

/// `[On Play][When Digivolving][When Attacking][OPT]`: by trashing 1 dv card of a [Bagra Army] host
/// (cross-stack), a [Bagra Army] Digimon gains ＜Blocker＞ + ＜Retaliation＞ until the opponent's turn ends.
static GRANT_BLOCKER_RETALIATION_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| grantees(ctx),
        accept: None,
        count: CostCardCount::Exact(1),
        prompt: &COST_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let dur = until_their_turn_end(ctx);
        // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board (the
        // cost strips a digivolution card, which can change what an effective trait reads).
        let hosts = grantees(ctx);
        if hosts.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(grantee) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &GRANT_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![grantee.clone()],
                keyword: Kw::Blocker,
                duration: dur.clone(),
            },
            Op::GrantKeyword {
                targets: vec![grantee],
                keyword: Kw::Retaliation,
                duration: dur,
            },
        ]))
    }),
});

/// inherited self-in-trash reactor: when an effect trashes this card from a digivolution stack,
/// ＜Draw 1＞.
fn inherited_trashed_draw(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-045",
    name: "ツワーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed Purple·Black Lv.3 line: purple OR black (Q2965,).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Damemon]: Cost 1 — a bare-bracket name
        // reference = exact name (`name_exact`, §2-3-1-2; the Belphemon EX10-021 precedent).
        DigivolveReq {
            cost: 1,
            name_exact: Some("ダメモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::BAGRA_ARMY],
    properties: &[Property::Rush, Property::Collision],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ダメモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["チューチューモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞",
                "【消滅時】≪セーブ≫",
                "【消滅時】《儲存》",
                "【消灭时】《保存》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing any 1 digivolution card of your [Bagra Army] trait Digimon, 1 of your [Bagra Army] trait Digimon gains ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends.",
                "【登場時】【進化時】【アタック時】[ターンに1回]特徴に「バグラ軍」を持つ自分のデジモンの進化元を選んで1枚破棄することで、相手のターン終了まで、特徴に「バグラ軍」を持つ自分のデジモン1体は≪ブロッカー≫と≪道連れ≫を得る。",
                "【登場時】【進化時】【攻擊時】［每回合1次］選擇並廢除1張我方擁有「巴古拉軍」特徵的數碼寶貝進化元卡，在對方回合結束前，我方1隻擁有「巴古拉軍」特徵的數碼寶貝獲得《格擋》和《同行》。",
                "【登场时】【进化时】【攻击时】[每回合1次]可选择并丢弃我方拥有“巴格拉军”特征的数码宝贝的1张进化源，直到对方的回合结束为止，我方1只拥有“巴格拉军”特征的数码宝贝获得《阻挡者》和《同归于尽》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from a [Bagra Army] trait Digimon's digivolution cards, ＜Draw 1＞.",
                "このカードが特徴に「バグラ軍」を持つデジモンの進化元から効果で破棄されたとき、≪1ドロー≫。",
                "這張卡片因效果而從擁有「巴古拉軍」特徵的數碼寶貝進化元中被廢除時，《1抽》。",
                "当此卡牌因效果从拥有“巴格拉军”特征的数码宝贝进化源中被丢弃时，《抽1张卡》。",
            ),
        },
    ],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &GRANT_BLOCKER_RETALIATION_STAGES,
        };
        &[
            BOX_0.at(When::OnPlay),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| save_on_deletion(ctx),
                },
            ),
            Effect::new(
                When::ThisDigivolutionCardTrashed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: Some(EffectCondition::AtTrigger(|ctx| {
                        trashed_from_host_with_traits(
                            ctx,
                            &[&crate::card_query::catalog::ex10_045::TRAIT_EXACT_1],
                        )
                    })),
                    run: |ctx| inherited_trashed_draw(ctx),
                },
            ),
        ]
    },
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Bagra Army] host / grantee.
    static BAGRA: CardDef = CardDef {
        number: "T-BAGRA",
        name: "BagraDigi",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Bagra Army] host over Tuwarmon (for the inherited trash reactor).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(1),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(1),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 4);
        assert!(
            CARD.properties.contains(&Property::Rush),
            "printed ＜Rush＞"
        );
        assert!(
            CARD.properties.contains(&Property::Collision),
            "printed ＜Collision＞"
        );
        // Printed Purple/Black Lv.3 cost-3 line — a colour list in ONE slot is an OR (Q2965,
        // ), so two single-colour lines.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 3),
            "printed Purple Lv.3 cost-3 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3),
            "printed Black Lv.3 cost-3 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ダメモン") && r.cost == 1),
            "SDC [Damemon] cost-1 line"
        );
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert_eq!(
            CARD.digixros[0].materials.len(),
            2,
            "DigiXros [Damemon]×[ChuuChuumon]"
        );
        assert!(
            CARD.digixros[0]
                .materials
                .iter()
                .any(|m| matches!(m.name, NameRequirement::Exact(["ダメモン"])))
        );
        assert!(
            CARD.digixros[0]
                .materials
                .iter()
                .any(|m| matches!(m.name, NameRequirement::Exact(["チューチューモン"])))
        );
        assert_eq!(CARD.effects.len(), 5);
        assert_eq!(CARD.effects[4].when, When::ThisDigivolutionCardTrashed);
    }

    // Printed ＜Rush＞ / ＜Collision＞ live while Tuwarmon is the active top.
    #[test]
    fn printed_keywords_live_on_top() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-045"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Rush));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Collision));
    }

    // [On Play][OPT]: trash a dv card from a [Bagra Army] host (cross-stack) → grant a [Bagra Army]
    // Digimon ＜Blocker＞ + ＜Retaliation＞. Pure `run`, revert-proof via the op set.
    #[test]
    fn opt_trashes_cross_stack_grants_blocker_retaliation() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &PLAIN]);
        let mut g = base();
        g.turn_count = 3;
        // Grantee/self = Tuwarmon ([Bagra Army]) at iid 1 (no under-cards).
        g.players[0].battle.push(inst(1, &["EX10-045"]));
        // Another [Bagra Army] host (iid 2) carrying an under-card at index 0 — the cross-stack cost.
        g.players[0].battle.push(inst(2, &["T-PLN", "T-BAGRA"]));
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // cost pick: the under-card (flat list index 0)
            Answer::Iids(vec![1]), // grantee = Tuwarmon (iid 1)
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-045".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let (_, resolved) = crate::sim::Sim::test_cost_body(&CARD.effects[0], &ctx, &answers)
            .expect("resolves payment and benefit");
        assert_eq!(
            resolved.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack()
                .len(),
            1,
            "the other host lost its chosen under-card"
        );
        assert!(crate::has_keyword(&resolved, &reg, 1, Property::Blocker));
        assert!(crate::has_keyword(
            &resolved,
            &reg,
            1,
            Property::Retaliation
        ));
    }

    // §15-7-2 / §15-7-3 (Q2006): the digivolution card did NOT go — a BT10-084 Tactimon
    // redirect that runs short, or a [X Antibody] guard excluding it — so the "by
    // trashing" condition is unmet and NO keyword is granted.
    #[test]
    fn an_unpaid_trash_grants_no_keywords() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &PLAIN]);
        let mut g = base();
        g.turn_count = 3;
        g.players[0].battle.push(inst(1, &["EX10-045"]));
        g.players[0].battle.push(inst(2, &["T-PLN", "T-BAGRA"]));
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![1]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-045".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(_) = CARD.effects[0].test_run(&ctx).expect("no pause")
        else {
            panic!("expected a two-step outcome");
        };
        // The cost was not performed: the report is incomplete, and the engine ends a `Paid`
        // effect before its continuation — nothing is granted.
        assert!(
            !crate::Applied::test_from_reports(vec![crate::OpReport::dv_removed(2, 1, 0)])
                .cost_paid(),
            "the cost was not performed ⇒ nothing is granted"
        );
    }

    // box #0 [On Play] (real drive): trash a dv card from a [Bagra Army] host (cross-stack) → grant a
    // [Bagra Army] Digimon ＜Blocker＞ + ＜Retaliation＞.
    #[test]
    fn on_play_real_grants_blocker_retaliation() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["EX10-045".into()];
        g.players[0].battle.push(inst(2, &["T-PLN", "T-BAGRA"])); // the cross-stack cost source
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![100]),
            ],
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 100, Property::Blocker),
            "grantee (the played Tuwarmon) gained ＜Blocker＞"
        );
        assert!(crate::has_keyword(c, &reg, 100, Property::Retaliation));
    }

    // box #1 [When Digivolving] (real drive): the same body, via a real digivolve.
    #[test]
    fn when_digivolving_real_grants_blocker_retaliation() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &BAGRA, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"])); // the digivolve source
        g.players[0].hand = vec!["EX10-045".into()];
        g.players[0].deck = vec!["T-SRC3".into()]; // §8-1-3 draw
        g.players[0].battle.push(inst(2, &["T-PLN", "T-BAGRA"])); // the cross-stack cost source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![1])),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the digivolved Tuwarmon gained ＜Blocker＞ from [When Digivolving]"
        );
    }

    // box #2 [When Attacking] (real drive): the same body, via a real attack.
    #[test]
    fn when_attacking_real_grants_blocker_retaliation() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &PLAIN]);
        let mut g = base();
        let mut tuwar = inst(1, &["EX10-045"]);
        tuwar.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(tuwar);
        g.players[0].battle.push(inst(2, &["T-PLN", "T-BAGRA"])); // the cross-stack cost source
        g.players[1].security = vec!["T-PLN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
            ],
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the attacker gained ＜Blocker＞ from [When Attacking]"
        );
    }

    // §15-7-4: the "by trashing" cost is offered as a labeled gate, and declining it trashes
    // nothing and grants nothing.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["EX10-045".into()];
        g.players[0].battle.push(inst(2, &["T-PLN", "T-BAGRA"])); // the cross-stack cost source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&COST_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(2),
            "declined — the digivolution card stayed"
        );
        assert!(
            !crate::has_keyword(c, &reg, 100, Property::Blocker),
            "declined — no ＜Blocker＞ granted"
        );
    }

    // [OPT] REVERT-PROOF: the only host is NOT [Bagra Army] → no cost source → no-op.
    #[test]
    fn opt_no_op_without_bagra_host_under_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-045"])); // [Bagra Army] grantee but no under-card
        g.players[0].battle.push(inst(2, &["T-PLN", "T-PLN"])); // host is NOT [Bagra Army]
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-045".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[0].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no [Bagra Army] host with an under-card → the cost can't be paid → no-op"
        );
    }

    // [On Deletion] ＜Save＞: a deleted Tuwarmon is placed under a Tamer.
    #[test]
    fn on_deletion_saves_under_tamer() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletemon",
            card_type: CardType::Option,
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &DEL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-045"])); // Tuwarmon to be deleted
        g.players[0].battle.push(inst(2, &["T-TMR"])); // the Tamer to save under
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            ));
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().contains(&"EX10-045".to_string()),
            "Tuwarmon was saved under the Tamer"
        );
    }

    // Inherited: an effect trashes Tuwarmon from a digivolution stack → ＜Draw 1＞.
    #[test]
    fn effect_trash_draws_one() {
        let reg = Registry::new(vec![&CARD, &HOST, &TRASHER]);
        let mut g = base();
        g.turn = 1;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX10-045", "T-HOST"])); // Tuwarmon at stack index 0
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        g.players[1].battle.push(inst(9, &["T-TRASH"]));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|x| x == "EX10-045")),
            "Tuwarmon was trashed from the digivolution cards"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "the reactor drew 1 card"
        );
    }
}
