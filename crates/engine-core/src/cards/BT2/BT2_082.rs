//! BT2-082 Diaboromon（ディアボロモン） — White Digimon, Lv.6, DP 10000, play cost 14, Mega, [Unidentified], Unknown.
//! Digivolve: Black Lv.5: Cost 4.
//! Effect: [When Attacking] You may play 1 [Diaboromon] Token without paying its memory cost.
//!         (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP, and
//!         are Mega form, Unidentified type, and Unknown attribute.)
//!         [All Turns] When this Digimon would be deleted in battle, you may delete one of your
//!         other [Diaboromon] to prevent this Digimon from being deleted.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-8-5.

use crate::card_query::catalog::bt2_082 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_082::PREVENT_GATE;
use crate::decision::prompt::catalog::bt2_082::PREVENT_PICK;
use crate::decision::prompt::catalog::bt2_082::TOKEN_GATE;

// [When Attacking] You may play 1 [Diaboromon] Token without paying its memory cost.
fn when_attacking_token(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT2-Diaboromon-Token".into(),
        count: 1,
    }]))
}

// [All Turns] When this would be deleted in battle, you may delete one of your other [Diaboromon]
// to prevent this Digimon from being deleted.
static WOULD_BE_DELETED_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, cause } = ctx.event.clone() else {
            return false;
        };
        if cause != Cause::Battle {
            return false; // "would be deleted IN BATTLE"
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // `When::WouldBeDeleted` is subject-keyed (`Event::WouldBeDeleted.subject()` = the deleted
        // instance), so `iid == host` always — guard anyway for clarity.
        if iid != host {
            return false;
        }
        // "one of your OTHER [Diaboromon]" — the controller's other field Digimon (incl. the token,
        // which is also named "ディアボロモン") named Diaboromon.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid)
                            .is_some_and(|d| d.matches_name(&query::PRINTED_1))
                    })
                    .collect()
            },
            read: None,
            prompt: &PREVENT_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT2-082",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 [Diaboromon] Token without paying its memory cost. (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP, and are Mega form, Unidentified type, and Unknown attribute.)",
                "【アタック時】「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。",
                "【攻擊時】使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的衍生物不需耗費消耗值即可登場。",
                "【攻击时】可以不支付费用登场1张“超恶魔兽”（数码宝贝·费用14·Lv.6·白·究极体·不明·种族不明·DP3000）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted in battle, you may delete one of your other [Diaboromon] to prevent this Digimon from being deleted.",
                "【お互いのターン】このデジモンがバトルで消滅するとき、他の自分の「ディアボロモン」1体を消滅させることで、このデジモンは消滅しない。",
                "【雙方回合】此數碼寶貝在對戰中消滅時，使我方1隻其他的「超惡魔獸」消滅，則此數碼寶貝不會消滅。",
                "【双方的回合】当此数码宝贝在战斗中被消灭时，可消灭我方的另1只“超恶魔兽”使此数码宝贝存活。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_token(ctx),
            },
        ),
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_DELETED_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt2_diaboromon_token::CARD as TOKEN;

    // A big attacker (12000) for the battle-deletion prevent test.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &TOKEN, &BIG, &FILLER])
    }

    // box1 [When Attacking]: opting in creates 1 [Diaboromon] Token on the field (free).
    #[test]
    fn when_attacking_creates_a_diaboromon_token() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT2-082"], false));
        g.players[1].security = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut r = r;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-Diaboromon-Token")),
            "a [Diaboromon] Token was created"
        );
    }

    // box2 WouldBeDeleted: with a [Diaboromon] Token to sacrifice, a battle deletion of Diaboromon
    // is prevented by deleting the token instead.
    #[test]
    fn prevents_battle_deletion_by_deleting_a_token() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks p0's Diaboromon
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        // p0's 10000 Diaboromon (suspended → attackable) + a token to sacrifice.
        g.players[0].battle.push(inst(1, &["BT2-082"], true));
        g.players[0]
            .battle
            .push(inst(2, &["BT2-Diaboromon-Token"], false));
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // 12000 attacker
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut r = r;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Diaboromon wasn't deleted (the prevent was paid)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the token was deleted as the cost"
        );
    }

    // box2 negative: with NO other [Diaboromon], the battle deletion goes through.
    #[test]
    fn no_other_diaboromon_means_deletion_happens() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT2-082"], true));
        g.players[1].battle.push(inst(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut r = r;
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "no sacrifice → deleted"
        );
    }

    // §15-7-2 (BT24-018 Q5599): the only [Diaboromon] available as the sacrifice can't be
    // deleted by effects, so the prevention's cost is never paid — and an unpaid cost buys no
    // replacement. Diaboromon leaves after all.
    #[test]
    fn an_undeletable_sacrifice_lets_the_battle_deletion_through() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT2-082"], true));
        let mut sac = inst(2, &["BT2-Diaboromon-Token"], false);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[1].battle.push(inst(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 40, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune token survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — Diaboromon was deleted"
        );
    }
}
