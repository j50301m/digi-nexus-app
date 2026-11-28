//! BT7-031 Herissmon（エリスモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Data.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn] When this card is trashed due to activating this Digimon's
//!            ＜Digi-Burst＞, return this card to its owner's hand.
//! Security: (none)
//!
//! M4 (BT4 mirror): the inherited box is a self-in-trash reactor on `When::TrashedAsDigiBurstCost`
//! (`ActiveAt::Inherited`) — scanned over the cards just trashed as a ＜Digi-Burst＞ cost
//! (`Op::TrashChosenDigivolution { digiburst: true }`), enqueued as pending so the ＜Digi-Burst＞
//! effect resolves FIRST (Q1551 — return AFTER the effect activates) and only then this card
//! returns from the trash to its owner's hand. The shared `common::digiburst_return_self_to_hand`
//! body owns the return. The printed `[Your Turn]` window is implicit: ＜Digi-Burst＞ is a
//! `[Main]`/`[Your Turn]` activation, so the cost-trash only ever happens on the controller's turn.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT7-031",
    name: "エリスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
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
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞, return this card to its owner's hand.",
            "【自分のターン】このデジモンが発揮した≪デジバースト≫でこのカードが破棄されたとき、このカードを手札に戻す。",
            "【我方回合】此數碼寶貝因發揮《數碼爆裂》效果而被廢除時，將此卡片放回手牌。",
            "【我方的回合】当此卡牌因此数码宝贝发动的《数码爆裂》效果而被丢弃时，将此卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::TrashedAsDigiBurstCost,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| digiburst_return_self_to_hand(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ＜Digi-Burst 1＞ host: [Main] trash 1 chosen digivolution card (the burst cost), then gain
    // 1 memory (the effect — must resolve BEFORE the return per Q1551).
    static BURSTER: CardDef = CardDef {
        number: "T-BURST",
        name: "Bursermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::DigiBurst(1)],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid
                        .clone()
                        .clone()
                        .is_some_and(|me| digivolution_card_count(ctx.game, me) >= 1)
                })),
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashChosenDigivolution {
                            iid: me,
                            count: Declared::Fixed(1),
                            digiburst: true,
                            selected: None,
                        },
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn returns_to_hand_after_digi_burst_resolves() {
        let reg = Registry::new(vec![&CARD, &BURSTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 20;
        // Burster over Herissmon (the burst-cost under-card).
        g.players[0].battle.push(stack(1, &["BT7-031", "T-BURST"]));
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-BURST".to_string()]);
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT7-031"),
            "Herissmon returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT7-031"),
            "it did not stay in the trash"
        );
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "the ＜Digi-Burst＞ effect (gain 1) still resolved"
        );
    }
}
