//! EX3-019 Paledramon（ペイルドラモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, [Dragon], Data, rarity U.
//! Digivolve: Blue Lv.3, cost 2.
//! Effect: [When Digivolving] Trash any digivolution card of 1 of your opponent's Digimon.
//! Inherited: [Opponent's Turn] When an opponent's Digimon with no digivolution cards would
//!            digivolve, increase the digivolution cost by 1.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_019::PICK_DIGIMON;
fn when_digivolving(ctx: &Ctx) -> RunResult {
    // Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let candidates: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(candidates, 1, 1, &PICK_DIGIMON)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    // "any digivolution card" — the activating player chooses which; the engine builds the pick
    // over the whole pile, face-down cards included.
    Ok(Outcome::Sequence(vec![Op::TrashChosenDigivolution {
        iid: target,
        count: Declared::Fixed(1),
        digiburst: false,
        selected: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-019",
    name: "ペイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Trash any digivolution card of 1 of your opponent's Digimon.",
            "【進化時】相手のデジモン1体の進化元を、選んで1枚破棄する。",
            "【進化時】選擇並廢除1張對方1隻數碼寶貝的進化元卡。",
            "【进化时】选择并丢弃对方1只数码宝贝的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    opponent_digivolve_surcharge: 1,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static U4: CardDef = CardDef {
        number: "T-U4",
        name: "Under4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static TOP5: CardDef = CardDef {
        number: "T-T5",
        name: "Top5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve Paledramon onto a Blue Lv.3, then trash 1 chosen digivolution
    // card of an opponent Digimon that has one.
    #[test]
    fn when_digivolving_trashes_one_opponent_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &BASE3, &U4, &TOP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["T-B3"])]; // the Blue Lv.3 source
        g.players[0].hand = vec!["EX3-019".into()];
        g.players[0].deck = vec!["T-B3".into(); 2];
        // opponent Digimon with 1 digivolution card (T-U4 under T-T5).
        g.players[1].battle = vec![inst(9, &["T-U4", "T-T5"])];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("foe");
        assert_eq!(
            foe.stack(),
            &["T-T5".to_string()],
            "the chosen digivolution card was trashed"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-U4".to_string())
        );
    }

    // A plain Lv.4 in hand digivolving from a Blue Lv.3 for a printed cost of 2.
    static TGT4: CardDef = CardDef {
        number: "T-TGT4",
        name: "Target4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Inherited [Opponent's Turn]: while EX3-019 is a digivolution card on the opponent's field, a
    // digivolution of a Digimon with NO digivolution cards costs 1 more. `source_stack` is the
    // digivolving instance, so the second case pays the printed cost (it has one).
    fn digivolve_paying(source_stack: &[&str]) -> i32 {
        let reg = Registry::new(vec![&CARD, &BASE3, &TGT4, &U4, &TOP5]);
        let mut g = Game::new();
        g.turn = 0; // p0 digivolves -> [Opponent's Turn] for p1, who holds the surcharge
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, source_stack));
        // EX3-019 as a DIGIVOLUTION CARD under an opponent Digimon - where its inherited box lives.
        g.players[1].battle.push(inst(2, &["EX3-019", "T-T5"]));
        g.players[0].hand = vec!["T-TGT4".into()];
        g.players[0].deck = vec!["T-B3".into()]; // 8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        8 - e.committed().memory
    }

    #[test]
    fn surcharge_is_paid_by_a_source_with_no_digivolution_cards() {
        assert_eq!(
            digivolve_paying(&["T-B3"]),
            3,
            "printed 2 + 1 surcharge = 3 paid"
        );
    }

    #[test]
    fn surcharge_skips_a_source_that_has_digivolution_cards() {
        assert_eq!(
            digivolve_paying(&["T-U4", "T-B3"]),
            2,
            "printed 2, no surcharge"
        );
    }
}
