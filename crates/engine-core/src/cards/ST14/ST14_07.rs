//! ST14-07 Baalmon（バアルモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Wizard], Free.
//! Digivolve: cost 3 from a Lv.4 Purple.
//! Effect: [When Digivolving] Trash the top 3 cards of your deck.
//!         [When Digivolving] This Digimon gains "[On Deletion] If there are 10 or more cards in
//!         your trash, you may play 1 [Beelzemon] from your trash without paying the cost" until
//!         the end of your opponent's turn.
//! Inherited: [Your Turn] While this Digimon has the [Wizard] or [Demon Lord] trait, it gets
//!            +2000 DP.
//! Security: (none)

use crate::card_query::catalog::st14_07 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st14_07::PICK_BEELZEMON;
use crate::decision::prompt::catalog::st14_07::RECUR_GATE;

fn when_digivolving_trash(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 3,
    }]))
}

fn grant_recur(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![me],
        source: "ST14-07".to_string(),
        effect_idx: 2, // the [On Deletion] granted body below
        expires: Duration::UntilNextTurn,
    }]))
}

fn granted_on_deletion(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.trash_len(ctx.controller) < 10 {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RECUR_GATE, |ctx| {
        let filter = CardFilter::any()
            .card_type(CardType::Digimon)
            .matches_name(&query::PRINTED_1);
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_zone_cards_prompt(
                ctx.controller,
                CardZone::Trash,
                filter,
                1,
                1,
                &PICK_BEELZEMON,
            ),
        )?;
        let Some(&idx) = picks.first() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: ctx.controller,
            zone: Zone::Trash,
            index: idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "ST14-07",
    name: "バアルモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Free,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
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
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] Trash the top 3 cards of your deck.",
                "【進化時】自分のデッキの上から3枚破棄する。",
                "【進化時】從我方卡組最上面廢除3張卡片。",
                "【进化时】丢弃我方卡组最上方的3张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] This Digimon gains \"[On Deletion] If there are 10 or more cards in your trash, you may play 1 [Beelzemon] from your trash without paying the cost\" until the end of your opponent's turn.",
                "【進化時】次の相手のターン終了まで、このデジモンは「【消滅時】自分のトラッシュが10枚以上のとき、自分のトラッシュから「ベルゼブモン」1枚をコストを支払わずに登場できる。」の効果を得る。",
                "【進化時】在下一個對方回合結束前，此數碼寶貝獲得「【消滅時】我方廢卡區有10張卡片以上時，從我方廢卡區中1張「墮天地獄獸」不需耗費消耗值即可登場。」的效果。",
                "【进化时】直到下个对方的回合结束为止，此数码宝贝获得“【消灭时】当我方的废弃区中有10张或更多卡牌时，可以从我方的废弃区中不支付费用登场1张“别西卜兽”。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If there are 10 or more cards in your trash, you may play 1 [Beelzemon] from your trash without paying the cost",
                "【消滅時】自分のトラッシュが10枚以上のとき、自分のトラッシュから「ベルゼブモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】我方廢卡區有10張卡片以上時，從我方廢卡區中1張「墮天地獄獸」不需耗費消耗值即可登場。",
                "【消灭时】当我方的废弃区中有10张或更多卡牌时，可以从我方的废弃区中不支付费用登场1张“别西卜兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_recur(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |argument_0| {
                inherited_wizard_dl_condition(
                    argument_0,
                    &crate::card_query::catalog::st14_07::TRAIT_EXACT_1,
                    &crate::card_query::catalog::st14_07::TRAIT_EXACT_2,
                )
            },
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-BASE4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BEEL: CardDef = CardDef {
        number: "T-BEEL",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OPPBIG",
        name: "Oppbig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Baalmon on the field, with the recur grant pre-installed if `granted`. trash holds 10
    // fillers (so post-deletion the count clears 10) plus a Beelzemon to recur. An opponent
    // 15000 is suspended so Baalmon (7000) can attack it and lose → deleted.
    fn deletion_game(granted: bool) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        let mut baal = stack_of(1, &["T-BASE4", "ST14-07"]);
        if granted {
            baal.installed_mut().push(Installed {
                display_origin: None,
                id: 0,
                granter: None,
                granted_source: None,
                source: "ST14-07".to_string(),
                effect_idx: 2,
                expires: crate::DurationData::UntilNextTurn,
            });
        }
        g.players[0].battle.push(baal);
        let mut trash: Vec<String> = (0..10).map(|i| format!("J{i}")).collect();
        trash.push("T-BEEL".into());
        g.players[0].trash = (trash).into_iter().map(Into::into).collect();
        let mut opp = stack_of(20, &["T-OPPBIG"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        g.next_iid = 100;
        g
    }

    #[test]
    fn when_digivolving_trashes_3_and_installs_grant() {
        let reg = Registry::new(vec![&CARD, &BASE4, &BEEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BASE4"]));
        g.players[0].hand = vec!["ST14-07".into()];
        g.players[0].deck = vec!["X1".into(), "X2".into(), "X3".into(), "X4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 3); // milled 3
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert!(
            inst.installed()
                .iter()
                .any(|i| i.source == "ST14-07" && i.effect_idx == 2)
        ); // grant installed
    }

    #[test]
    fn granted_on_deletion_plays_beelzemon_from_trash() {
        let reg = Registry::new(vec![&CARD, &BASE4, &BEEL, &OPP_BIG]);
        let g = deletion_game(true);
        let mut e = Engine::new(g, &reg);
        // Baalmon attacks the suspended 15000, loses, is deleted → granted [On Deletion] fires.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            }),
            StepResult::AwaitDecision
        );
        // "you may"
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // pick the Beelzemon
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BEEL".to_string()])
        ); // recurred
        assert!(!c.players[0].trash.iter().any(|x| x == "T-BEEL")); // left the trash
    }

    #[test]
    fn without_grant_no_recur_on_deletion() {
        // The [On Deletion] body is `ActiveAt::Granted` — without the install it must NOT fire as a
        // printed effect (M7 sentinel). Same board minus the grant ⇒ no decision, no recur.
        let reg = Registry::new(vec![&CARD, &BASE4, &BEEL, &OPP_BIG]);
        let g = deletion_game(false);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            }),
            StepResult::Idle // no granted trigger → resolves with no decision
        );
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|x| x == "T-BEEL")); // Beelzemon stayed in trash
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        static HOST: CardDef = CardDef {
            number: "TEST-DP-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            traits: &[crate::TypeTrait::DEMON_LORD],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        let mut host = Instance::new(1, vec![CARD.number.into(), HOST.number.into()]);
        host.suspended = false;
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
    }
}
