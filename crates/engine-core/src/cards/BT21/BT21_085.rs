//! BT21-085 Davis Motomiya.
//! tamer; blue, red; play cost 4; level none; DP none.
//! Traits: Hero.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.[Main] By suspending this Tamer and trashing the top stacked card of 1 of your [Armor Form] trait Digimon, ＜Draw 1＞ and gain 1 memory.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_085::MAIN_GATE;
use crate::decision::prompt::catalog::bt21_085::TRASH_PICK;

/// "1 of your [Armor Form] trait Digimon" — a friendly field Digimon whose TOP card carries the
/// explicit "Armor Form" trait.
fn armor_form_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt21_085::TRAIT_EXACT_1.matches(&d)
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// The [Armor Form] Digimon whose top stacked card the cost can trash — the second half of the
/// two-action cost, so both the declaration check and the run read it from here.
fn armor_form_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| armor_form_digimon(&d))
        })
        .collect()
}

/// Both halves of the by-cost are performable: this Tamer can suspend AND some [Armor Form]
/// Digimon has a top stacked card to trash (§15-8-4-4-1, Q5363 — all-or-nothing).
fn can_pay_the_two_action_cost(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some_and(|me| {
        !is_suspended(ctx.game, &me)
            && !ctx.restricted(&me, Restriction::Suspend)
            && !armor_form_hosts(ctx).is_empty()
    })
}

static MAIN_TRASH_AND_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::suspend_self(),
        CostStep::material(SuspendMaterial::TrashFieldTop {
            host: CostPlacementHost::Field {
                candidates: armor_form_hosts,
                prompt: &TRASH_PICK,
                auto_single: false,
            },
        }),
    )),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::Draw {
                player: ctx.controller,
                n: 1,
            },
            Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT21-085",
    name: "本宮大輔",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::HERO],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By suspending this Tamer and trashing the top stacked card of 1 of your [Armor Form] trait Digimon, ＜Draw 1＞ and gain 1 memory.",
                "【メイン】このテイマーをレストさせ、特徴に「アーマー体」を持つ自分のデジモン1体に重ねられているカードを上から1枚破棄することで、≪1ドロー≫し、メモリー+1。",
                "【主要】使此馴獸師休息，從上面廢除1張疊放在我方1隻擁有「裝甲體」特徵的數碼寶貝的卡片，《1抽》、記憶體+1。",
                "【主要】可将此驯兽师转换为休息状态，然后丢弃重叠在我方1只拥有“装甲体”特征的数码宝贝最上方的1张卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed. Both halves count (Q5363): a suspend-locked source cannot pay, and
                // neither can a board with no [Armor Form] top card to trash.
                condition: Some(EffectCondition::AtActivation(can_pay_the_two_action_cost)),
                stages: &MAIN_TRASH_AND_DRAW_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Armor Form] Digimon with an under-card (so trashing the top de-forms rather than deletes).
    static ARMOR_BASE: CardDef = CardDef {
        number: "T-ABASE",
        name: "ArmorBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ARMOR_TOP: CardDef = CardDef {
        number: "T-ATOP",
        name: "Armormon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[],
        form: Form::Armor,
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: suspend this Tamer, trash the [Armor Form] Digimon's top stacked card, draw 1 + gain 1.
    #[test]
    fn main_trashes_armor_top_and_draws() {
        let reg = Registry::new(vec![&CARD, &ARMOR_BASE, &ARMOR_TOP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-085"], false)); // the Tamer
        g.players[0]
            .battle
            .push(inst(2, &["T-ABASE", "T-ATOP"], false)); // an [Armor Form] Digimon
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-ABASE".to_string()]),
            "the [Armor Form] top was trashed → de-formed to the under-card"
        );
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "＜Draw 1＞");
        assert_eq!(c.memory, 3 + 1, "gain 1 memory");
    }

    // §15-7-4: declining the gate suspends nothing, trashes nothing and draws nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &ARMOR_BASE, &ARMOR_TOP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-085"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-ABASE", "T-ATOP"], false));
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the Tamer stayed unsuspended"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(2),
            "the [Armor Form] stack is untouched"
        );
        assert_eq!(c.players[0].hand.len(), hand_before, "no draw");
        assert_eq!(c.memory, 3, "no memory gained");
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_with_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-085"], false));
        g.players[1].battle.push(inst(2, &["T-PLAIN"], false));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory - before,
            1,
            "+1 memory (opponent has a Digimon)"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT21-085".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-085")),
            "Davis Motomiya played from security for free"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: an activation-type box is not declarable while its cost cannot be performed.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &ARMOR_BASE, &ARMOR_TOP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT21-085"], false)));
        g.players[0]
            .battle
            .push(inst(2, &["T-ABASE", "T-ATOP"], false));
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Davis Motomiya cannot declare the [Main]: {legal:?}"
        );
    }

    // Q5363: the by-cost joins TWO actions, so the same rule bars the declaration when the second
    // half has nothing to act on — no [Armor Form] Digimon with a top stacked card to trash.
    #[test]
    fn main_not_offered_without_an_armor_form_top_card() {
        let reg = Registry::new(vec![&CARD, &ARMOR_BASE, &ARMOR_TOP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-085"], false));
        // A friendly Digimon that is NOT [Armor Form] — nothing the trash half can name.
        g.players[0].battle.push(inst(2, &["T-PLAIN"], false));
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "with no [Armor Form] host the [Main] cannot be declared: {legal:?}"
        );
        // The control: add one, and the same board offers it.
        g.players[0]
            .battle
            .push(inst(3, &["T-ABASE", "T-ATOP"], false));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "an [Armor Form] host with a top card makes it declarable"
        );
    }
}
