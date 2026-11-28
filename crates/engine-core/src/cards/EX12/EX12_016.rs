//! EX12-016 MetalGreymon（メタルグレイモン） — digimon / red·black / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Cyborg]·[ME]·[VB].
//! Digivolve: colors red·black; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕名称に「グレイモン」を含むLv.4/特徴「ME」/「VB」を持つLv.4:コスト3
//! ≪デコード《Lv.4以下の、名称に「アグモン」/「グレイモン」を含むか特徴「ME」/「VB」》≫【登場時】【進化時】DP6000以下の相手のデジモン1体を消滅させる。その後、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。
//! [特殊登場] アセンブリ-2:Lv.4以下の、名称に「アグモン」/「グレイモン」を含むか特徴「ME」/「VB」
//! Inherited: ≪デコード《Lv.4以下の、名称に「アグモン」/「グレイモン」を含むか特徴「ME」/「VB」》≫（このデジモンがバトル以外でバトルエリアを離れるとき、このデジモンの進化元から、指定のデジモンカード1枚をコストを支払わず登場できる）
//! Security: (none)

use crate::card_query::catalog::ex12_016 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_016::CURSE_PICK;
use crate::decision::prompt::catalog::ex12_016::DELETE_PICK;

/// The shared spec: [Agumon]/[Greymon] in name (contains, alias-aware) OR the [ME]/[VB] trait.
fn agumon_greymon_me_vb(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
        || query::PRINTED_2.matches(&d)
        || (crate::card_query::catalog::ex12_016::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_016::TRAIT_EXACT_2.matches(&d))
}

/// ＜Decode (Lv.4 or lower w/[Agumon]/[Greymon] in name or w/[ME]/[VB] trait)＞.
static DEC: DecodeSpec = DecodeSpec {
    level: Some(4),
    level_or_lower: true,
    is: Some(agumon_greymon_me_vb),
    ..DecodeSpec::EMPTY
};

/// The Assembly material: Lv.≤4 with the name/trait spec (Q6743 — per placed card).
fn assembly_lv4(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 4) && agumon_greymon_me_vb(d)
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opp ≤6000 DP; then curse 1 of their (other)
/// Digimon with the forced Main-start attack until their turn ends.
fn delete_then_curse(ctx: &Ctx) -> RunResult {
    let curse = |ctx: &Ctx| -> RunResult {
        Ok(
            match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &CURSE_PICK)? {
                Some(target) => Outcome::Sequence(vec![Op::GrantEffect {
                    targets: vec![target],
                    source: "EX12-016".to_string(),
                    effect_idx: 2, // the granted [Start of Your Main Phase] body below
                    expires: until_their_turn_end(ctx),
                }]),
                None => Outcome::Nothing,
            },
        )
    };
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Delete { iid }],
            move |ctx, _| curse(ctx),
        )),
        None => curse(ctx),
    }
}

/// The GRANTED body: "[Start of Your Main Phase] This Digimon attacks." — mandatory, from the
/// RECIPIENT's perspective (its controller's own Main start).
fn granted_start_main_attack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "[Start of YOUR Main Phase]" — the recipient's own turn
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker: me,
        end_of_turn: false,
        suspend: true,
        digimon_only: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-016",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::ME,
        crate::TypeTrait::VB,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.4 w/[Greymon] in name: Cost 3" (name-contains, no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.4 w/[ME] trait: Cost 3".
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ME"],
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.4 w/[VB] trait: Cost 3".
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["VB"],
            ..DigivolveReq::EMPTY
        },
    ],
    assembly: Some(AssemblyReq {
        discount: 2,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: assembly_lv4,
            count: 1,
        }]),
        distinct_names: false,
    }),
    properties: &[Property::Decode { spec: &DEC }],
    inherited_decode: &[&DEC],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 6000 DP or less. Then, give 1 of their Digimon \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends.",
                "【登場時】【進化時】DP6000以下の相手のデジモン1体を消滅させる。その後、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【登場時】【進化時】消滅對方1隻DP值6000以下的數碼寶貝。之後，在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【登场时】【进化时】消灭对方1只DP不高于6000的数码宝贝。此后，直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_then_curse(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_then_curse(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_start_main_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static SMALL: CardDef = CardDef {
        number: "T-SMALL16",
        name: "T-SMALL16",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The grant recipient (5000 DP — it wins the forced attack's security battle).
    static MID: CardDef = CardDef {
        number: "T-MID16",
        name: "T-MID16",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A >6000-DP Digimon (never a delete candidate).
    static BIG: CardDef = CardDef {
        number: "T-BIG16",
        name: "T-BIG16",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // Red Lv.4 digivolve target for the printed line (cost 4).
    static HOST4: CardDef = CardDef {
        number: "T-HOST416",
        name: "T-HOST416",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &SMALL, &MID, &BIG, &HOST4])
    }

    // [On Play]: delete the ≤6000 Digimon, curse the other; at THEIR Main start the granted
    // box forces its attack (it hits the player — one security check).
    #[test]
    fn on_play_deletes_then_forces_the_cursed_attack() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // cost 7 → -7: the turn passes, reaching THEIR Main start in this act
        g.next_iid = 100;
        g.players[0].hand = vec!["EX12-016".into()];
        g.players[0].security = vec![SecCard::down("T-SMALL16".into())];
        g.players[1].battle.push(inst(10, &["T-SMALL16"])); // ≤6000: the delete target
        g.players[1].battle.push(inst(11, &["T-MID16"])); // the grant recipient
        g.players[1].deck = vec!["T-SMALL16".into(); 4]; // their turn-start draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the delete pick pauses"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert!(
            !e.game().players[1].battle.iter().any(|i| i.iid == 10),
            "the delete completed before the curse pick"
        );
        let mut r = e.answer_choice(Answer::Iids(vec![11])); // the curse recipient
        // Turn passes (memory -7) → their Main start → the granted ForceAttack resolves
        // (its target pick / confirmations answered by the loop).
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 Digimon was deleted"
        );
        let cursed = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert!(
            cursed.suspended,
            "the granted [Start of Your Main Phase] box forced the attack"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the forced attack hit the player (one security check)"
        );
    }

    // No ≤6000 target: the delete pick is silently skipped; the grant still lands ("Then" is
    // not gated on the deletion).
    #[test]
    fn grant_lands_even_without_a_delete_target() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8; // stays p0's turn — observe the installed grant before it can fire
        g.next_iid = 100;
        g.players[0].hand = vec!["EX12-016".into()];
        g.players[1].battle.push(inst(20, &["T-BIG16"])); // 8000 DP: not deletable
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the curse pick pauses (the delete pick had no candidates)"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        let big = c.players[1].battle.iter().find(|i| i.iid == 20).unwrap();
        assert_eq!(big.installed().len(), 1, "the granted box is installed");
        assert!(
            !big.suspended,
            "nothing fired yet — their Main hasn't started"
        );
    }

    #[test]
    fn data_lines_and_specs() {
        assert_eq!(
            CARD.digivolve.len(),
            5,
            "Red + Black colour lines + the Greymon-name / ME / VB SDC lines"
        );
        assert_eq!(CARD.inherited_decode.len(), 1);
        let asm = CARD.assembly.as_ref().expect("Assembly -2");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 2);
        assert_eq!(slots.len(), 1);
        // The spec pred: name-contains vs trait vs neither; the slot adds the Lv.≤4 bound.
        static AGU3: CardDef = CardDef {
            number: "T-AGU16",
            name: "トイアグモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        static ME5: CardDef = CardDef {
            number: "T-ME516",
            name: "T-ME516",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::ME],
            ..CardDef::EMPTY
        };
        assert!(
            agumon_greymon_me_vb(LiveCard::loose(&AGU3)),
            "name-contains Agumon"
        );
        assert!(
            assembly_lv4(LiveCard::loose(&AGU3)),
            "Lv.3 Agumon-name fills the slot"
        );
        assert!(
            agumon_greymon_me_vb(LiveCard::loose(&ME5)),
            "the trait half matches"
        );
        assert!(
            !assembly_lv4(LiveCard::loose(&ME5)),
            "Lv.5 fails the slot's Lv.≤4 bound (Q6741/Q6743)"
        );
        assert!(
            !agumon_greymon_me_vb(LiveCard::loose(&SMALL)),
            "no name/trait match"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into MetalGreymon deletes the ≤6000 Digimon and curses the other.
    #[test]
    fn when_digivolving_deletes_then_curses() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-HOST416"]));
        g.players[0].hand = vec!["EX12-016".into()];
        g.players[1].battle.push(inst(10, &["T-SMALL16"])); // ≤6000: the delete target
        g.players[1].battle.push(inst(11, &["T-MID16"])); // the curse recipient
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision,
            "the delete pick pauses"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 Digimon was deleted"
        );
        let cursed = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert_eq!(cursed.installed().len(), 1, "the curse box is installed");
    }
}
