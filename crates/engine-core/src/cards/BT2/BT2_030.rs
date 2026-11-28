//! BT2-030 MetalSeadramon（メタルシードラモン） — Blue Lv.6 Digimon, DP 10000, play cost 11, Mega, [Cyborg], Data.
//! Digivolve: Lv.5 Blue, cost 3.
//! Effect: [On Play] Return up to 2 of your opponent's level 4 or lower Digimon to their hand.
//!         Trash all of the digivolution cards of those Digimon.
//!         [Your Turn] This Digimon can't be blocked by your opponent's Digimon with no
//!         digivolution cards.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_030::BOUNCE_PICK;

fn on_play_bounce(ctx: &Ctx) -> RunResult {
    let chosen =
        ctx.pick_digimons_prompt(Filter::opponent_digimon().max_level(4), 0, 2, &BOUNCE_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::ReturnToHand { targets: chosen }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-030",
    name: "メタルシードラモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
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
            "[On Play] Return up to 2 of your opponent's level 4 or lower Digimon to their hand. Trash all of the digivolution cards of those Digimon.",
            "【登場時】Lv.4以下の相手のデジモン2体までを手札に戻す。そのデジモンの持つ進化元は破棄する。",
            "【登場時】將對方至多2隻Lv.4以下的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元。",
            "【登场时】将对方最多2只等级不高于Lv.4的数码宝贝放回到其手牌中，丢弃那些数码宝贝的所有进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_bounce(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(
                Restriction::UnblockableByNoDigivolutionCards,
            )],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // On Play: bounce 2 of the opponent's Lv≤4 Digimon; their digivolution cards are trashed (§4-7-8).
    #[test]
    fn on_play_bounces_two_low_level_digimon() {
        let reg = Registry::new(vec![&CARD, &LOW, &HIGH, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT2-030".into()];
        g.players[1].battle.push(inst(10, &["T-EGG", "T-LOW"])); // Lv4 with a digivolution card
        g.players[1].battle.push(inst(11, &["T-LOW"])); // Lv4
        g.players[1].battle.push(inst(12, &["T-HIGH"])); // Lv5 → not a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10, 11]));
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11)
        ); // both bounced
        assert!(c.players[1].battle.iter().any(|i| i.iid == 12)); // Lv5 untouched
        assert!(c.players[1].hand.iter().filter(|x| *x == "T-LOW").count() == 2); // tops to hand
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG")); // §4-7-8 digivolution card trashed
    }

    // On Play with no legal target resolves with no prompt.
    #[test]
    fn on_play_no_low_level_target() {
        let reg = Registry::new(vec![&CARD, &HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT2-030".into()];
        g.players[1].battle.push(inst(12, &["T-HIGH"])); // only Lv5
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 12));
    }
}
