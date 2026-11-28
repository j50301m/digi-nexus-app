//! BT5-050 Weedmon（ザッソーモン） — Green Digimon, Lv.4, DP 3000, play cost 4, Champion, [Vegetation], Virus.
//! Digivolve: Green Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: [Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞,
//!            gain 1 memory.
//! Security: (none)
//!
//! M4 (mechanism): the inherited ＜Digi-Burst＞-cost self reactor on
//! `When::TrashedAsDigiBurstCost` (`ActiveAt::Inherited`). The near-twin of BT4-008 (which returns
//! itself to hand); BT5-050 instead gains 1 memory. The §16-14 cost-trash
//! (`Op::TrashChosenDigivolution { digiburst: true }`) enqueues this reactor as PENDING, so it
//! resolves AFTER the Digi-Burst effect (Q1155). The dispatch is keyed PER trashed card on that
//! card's OWN inherited effect (`Sim::enqueue_digiburst_trash_triggers`), so the event's `card` IS
//! this Weedmon and `owner` is the ＜Digi-Burst＞ activator (the turn player — the "[Your Turn]"
//! scope is implicit, a ＜Digi-Burst＞ only activates on your turn).

use crate::cards::prelude::*;

fn gain_memory_on_digiburst_trash(ctx: &Ctx) -> RunResult {
    let Event::TrashedAsDigiBurstCost { owner, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: *owner,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-050",
    name: "ザッソーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 1,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞, gain 1 memory.",
            "【自分のターン】このデジモンが発揮した≪デジバースト≫でこのカードが破棄されたとき、メモリーを+1する。",
            "【我方回合】此數碼寶貝因發揮《數碼爆裂》效果而被廢除時，記憶體+1。",
            "【我方的回合】当此卡牌因此数码宝贝发动的《数码爆裂》效果而被丢弃时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::TrashedAsDigiBurstCost,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| gain_memory_on_digiburst_trash(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ＜Digi-Burst 1＞ top Digimon: [Main] trash 1 chosen digivolution card (the burst cost). The
    // cost trashes the under-card (Weedmon), which then gains its owner 1 memory.
    static BURST: CardDef = CardDef {
        number: "T-BURST",
        name: "Burstmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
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
    fn gains_memory_when_trashed_by_digi_burst() {
        let reg = Registry::new(vec![&CARD, &BURST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack(1, &["BT5-050", "T-BURST"]));
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-BURST".to_string()]);
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT5-050"),
            "Weedmon stays trashed (it gains memory, it does NOT return)"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            1,
            "trashing Weedmon as a ＜Digi-Burst＞ cost gained 1 memory"
        );
    }
}
