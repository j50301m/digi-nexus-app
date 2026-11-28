//! EX9-004 Tanemon（タネモン） — Green Digi-Egg, In-Training, Bulb/DM/Ver.4.
//! Effect: (none printed)
//! Inherited: [Your Turn] [Once Per Turn] When any of your [Ver.4] trait Digimon are played, by
//!            trashing this Digimon's bottom face-down digivolution card, gain 1 memory.
//! Security: (none)
//!
//! References: §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_004::TRASH_FACEDOWN_GATE;

fn when_ver4_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false; // "any of YOUR … Digimon"
        }
        // The played Digimon must carry the [Ver.4] trait.
        let is_ver4 = top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| crate::card_query::catalog::ex9_004::TRAIT_EXACT_1.matches(&d));
        if !is_ver4 {
            return false;
        }
        true
    })
}

static WHEN_VER4_PLAYED_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_FACEDOWN_GATE),
    payment: CostPlan::One(CostPart::TrashBottomFacedown {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX9-004",
    name: "タネモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::BULB,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_4,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When any of your [Ver.4] trait Digimon are played, by trashing this Digimon's bottom face-down digivolution card, gain 1 memory.",
            "【自分のターン】[ターンに1回]特徴に「Ver.4」を持つ自分のデジモンが登場したとき、このデジモンの裏向きの進化元を下から1枚破棄することで、メモリー+1。",
            "【我方回合】［每回合1次］我方擁有「Ver.4」特徵的數碼寶貝登場時，從下面廢除此數碼寶貝背面朝上的進化元卡1張，記憶體+1。",
            "【我方的回合】[每回合1次]当我方拥有“Ver.4”特征的数码宝贝登场时，可丢弃此数码宝贝最下方的1张正面朝下的进化源，并使内存值+1。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenPlayed,
        StagedEffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(when_ver4_played_trigger)),
            stages: &WHEN_VER4_PLAYED_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static VER4: CardDef = CardDef {
        number: "T-VER4",
        name: "Ver4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DM, crate::TypeTrait::VER_4],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], facedown: usize) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_facedown_digivolution((0..facedown).map(|_| "T-HOST".to_string()).collect())
    }

    // The board the play happens on: Tanemon buried under a host that may or may not carry a
    // face-down digivolution card, and `played` waiting in hand.
    fn board(facedown: usize, played: &str) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // above the play cost, so paying it doesn't hand the turn over
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-004", "T-HOST"], facedown));
        g.players[0].hand = vec![(played.to_string()).into()];
        g
    }

    // Inherited [Your Turn][OPT]: playing a [Ver.4] Digimon trashes the host's bottom face-down
    // digivolution card and gains 1 memory.
    #[test]
    fn ver4_played_trashes_facedown_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER4]);
        let mut e = Engine::new(board(1, "T-VER4"), &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)], // §15-7-4: accept the trash cost
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host is still on the board");
        assert!(
            host.facedown_digivolution().is_empty(),
            "the bottom face-down digivolution card was paid as the cost"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-HOST"));
        // 10 − 4 (play cost) + 1 (the effect's gain) = 7.
        assert_eq!(c.memory, 7);
    }

    // §15-7-4: trashing the face-down digivolution card is the player's choice — declining keeps it
    // and gains no memory.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER4]);
        let mut e = Engine::new(board(1, "T-VER4"), &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("a readable decision").clone();
            if d.prompt.label.as_ref() == Some(&TRASH_FACEDOWN_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(saw_gate, "the trash cost was offered as a gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.facedown_digivolution().len()),
            Some(1),
            "declined → the face-down digivolution card stays"
        );
        assert_eq!(c.memory, 6, "declined → only the play cost was paid");
    }
    // §15-7-2: with no face-down digivolution card the cost is unpayable, so nothing happens.
    #[test]
    fn no_facedown_skips() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER4]);
        let mut e = Engine::new(board(0, "T-VER4"), &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(e.committed().memory, 6, "only the play cost was paid");
    }

    // "any of your [Ver.4] trait Digimon": playing a plain Digimon does not trigger it.
    #[test]
    fn non_ver4_played_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER4]);
        let mut e = Engine::new(board(1, "T-HOST"), &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(c.memory, 7, "only the play cost (3) was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.facedown_digivolution().len()),
            Some(1),
            "the face-down digivolution card was not spent"
        );
    }
}
