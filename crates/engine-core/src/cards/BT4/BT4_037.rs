//! BT4-037 Kudamon（クダモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Holy Beast], Vaccine,
//! rarity C.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Play] You may trash the top card of your security stack to have 1 of your opponent's
//!         Digimon get -2000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]` — an optional §15-7 "by trashing the top of your security" cost: yes/no gate, then
//! the mandatory target pick. Q1205: with an EMPTY security stack the cost is unpayable, so the
//! whole effect can't be activated → no offer. §15-7-5: an opponent with no Digimon still gets the
//! question — the debuff half then finds nothing. Cost = `Op::TrashSecurityTop{ player: controller,
//! n: 1 }`; benefit = `Op::ModifyDp{ delta: -2000, Duration::ThisTurn }`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_037::GATE;
use crate::decision::prompt::catalog::bt4_037::TARGET_PICK;

const ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;

        if ctx.game.security_len(p) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT4-037",
    name: "クダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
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
            "[On Play] You may trash the top card of your security stack to have 1 of your opponent's Digimon get -2000 DP for the turn.",
            "【登場時】自分のセキュリティを上から1枚破棄することで、このターンの間、相手のデジモン1体のDPを-2000する。",
            "【登場時】從我方安全區最上面廢除1張卡片，在這個回合，對方1隻數碼寶貝的DP值-2000。",
            "【登场时】可丢弃我方安防区最上方的1张卡牌，本回合中，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn trashes_security_and_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-037".into()];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision); // gate
        r = e.answer_choice(Answer::Bool(true));
        assert_eq!(r, StepResult::AwaitDecision); // target (forced single)
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "one security card trashed");
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "3000 − 2000 this turn"
        );
    }

    // §15-7-5 (ruling 99): the security trash is offered with an empty opponent board — the debuff
    // half then finds nothing. The security card really goes to the trash (a player may want it
    // there) and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_security_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-037".into()];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        // The opponent fields nothing.
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the security-trash cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "the debuff half asks nothing — no opponent Digimon"
        );
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "the cost really was paid");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the security card reached the trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn cannot_activate_with_empty_security() {
        // Q1205: no security to trash ⇒ no offer at all.
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-037".into()];
        g.players[0].security = vec![]; // empty
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "empty security ⇒ the [On Play] is silent"
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            3000,
            "unchanged"
        );
    }
}
