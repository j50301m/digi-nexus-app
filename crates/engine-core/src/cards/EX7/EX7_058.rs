//! EX7-058 LadyDevimon (X Antibody)（レディーデビモンX抗体） — Digimon / Purple / Lv.5 / DP 8000 / play 8 / Ultimate / Virus /
//!   [Fallen Angel]/[X Antibody].
//! Digivolve (standard): Purple Lv.4: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] [LadyDevimon]: Cost 0 (bare-bracket exact name).
//! [Effect]
//!   [On Play] [When Digivolving] Until the end of your opponent's turn, give 1 of their Digimon
//!     "[End of Attack] Delete this Digimon." Then, if [LadyDevimon] or [X Antibody] is in this
//!     Digimon's digivolution cards, you may play 1 [Volée & Zerdrücken] Token.
//!     (Digimon/Lv. 4/Purple/5000 DP/＜Blocker＞＜Retaliation＞)
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, you may play
//!     1 level 4 or lower purple Digimon card from your trash without paying the cost.
//! [Security] (none)
//!
//! References: Q1827, Q3864, Q3865, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_058::GRANT_TARGET_PICK;
use crate::decision::prompt::catalog::ex7_058::PLAY_LE4_GATE;
use crate::decision::prompt::catalog::ex7_058::TOKEN_GATE;

/// A Lv.4-or-lower PURPLE Digimon card (the inherited trash-play target).
fn purple_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && d.printed_colors().contains(&Color::Purple)
}

/// The independent Token clause, read after the grant step when there is one.
fn maybe_play_token(ctx: &Ctx) -> RunResult {
    if self_dv_has_ladydevimon_or_x_antibody(ctx) && ctx.pick_yesno_prompt(&TOKEN_GATE)? {
        return Ok(Outcome::Sequence(vec![Op::CreateToken {
            player: ctx.controller,
            token: "EX7-VoleeZerdrucken".into(),
            count: 1,
        }]));
    }
    Ok(Outcome::Nothing)
}

/// `[On Play]`/`[When Digivolving]`: grant 1 opponent Digimon the granted "[End of Attack] Delete this
/// Digimon" body until the opponent's turn ends; then, if [LadyDevimon]/[X Antibody] is in this
/// Digimon's dv cards, a gated play of 1 [Volée & Zerdrücken] Token.
fn on_play_grant_and_token(ctx: &Ctx) -> RunResult {
    // The Token clause remains independent when no recipient exists or the grant is refused.
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_TARGET_PICK)?
    else {
        return maybe_play_token(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::GrantEffect {
            targets: vec![target],
            source: "EX7-058".to_string(),
            effect_idx: 2, // the granted [End of Attack] Delete-this body below
            expires: until_their_turn_end(ctx),
        }],
        |ctx, _| maybe_play_token(ctx),
    ))
}

/// Whether this Digimon's OWN digivolution cards (the under-stack, below the top) contain a card
/// NAMED [LadyDevimon] or NAMED [X Antibody] (both alias-aware).
///
/// BOTH brackets are bare, so both are §2-3-1-2 exact NAME references — Q1827 rules on this exact
/// "if [X] or [X Antibody] is in this Digimon's digivolution cards" wording that a card carrying the
/// [X-Antibody] TRAIT does NOT count; only a card whose NAME is [X Antibody] does.
fn self_dv_has_ladydevimon_or_x_antibody(ctx: &Ctx) -> bool {
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex7_058::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex7_058::NAME_EXACT_2)
}

/// GRANTED body (`ActiveAt::Granted`, `When::EndOfAttack`): the host (an opponent Digimon carrying
/// this grant) deletes itself at [End of Attack].
fn granted_delete_self(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: host }]))
}

/// Inherited `[Opponent's Turn][Once Per Turn]` `When::OnAnyDeletion`: when an OPPONENT's Digimon is
/// deleted on the opponent's turn, you may play 1 Lv.4-or-lower purple Digimon from your trash free.
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner != ctx.controller
            && ctx.game.turn() != ctx.controller
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_le4, &PLAY_LE4_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-058",
    name: "レディーデビモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [LadyDevimon]: Cost 0 (bare-bracket exact name, §2-3-1-2).
        DigivolveReq {
            cost: 0,
            name_exact: Some("レディーデビモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FALLEN_ANGEL, crate::TypeTrait::X_ANTIBODY],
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
                "[On Play] [When Digivolving] Until the end of your opponent's turn, give 1 of their Digimon \"[End of Attack] Delete this Digimon.\" Then, if [LadyDevimon] or [X Antibody] is in this Digimon's digivolution cards, you may play 1 [Volée & Zerdrücken] Token. (Digimon/Lv. 4/Purple/5000 DP/＜Blocker＞＜Retaliation＞)",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体に「【アタック終了時】このデジモンを消滅させる。」の効果を与える。その後、このデジモンの進化元に「レディーデビモン」/「X抗体」があるなら、「ヴォーレ＆ツェードルゥケン」（デジモン・Lv.4・紫・DP5000・≪ブロッカー≫≪道連れ≫）トークン1体を登場できる。",
                "【登場時】【進化時】在對方回合結束前，造成對方1隻數碼寶貝「【攻擊結束時】消滅此數碼寶貝。」的效果。之後，若此數碼寶貝的進化元中有「女惡魔獸」/「X抗體」，1隻「Volée＆Zerdrücken」（數碼寶貝・Lv.4・紫・DP5000・《格擋》《同行》）的指示物可以登場。",
                "【登场时】【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝“【攻击结束时】消灭此数码宝贝。”效果。此后，若此数码宝贝的进化源中存在“女恶魔兽”/“X抗体”，则可以登场1只“突袭＆粉碎”（数码宝贝·Lv.4·紫色·DP5000·《阻挡者》《同归于尽》）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon are deleted, you may play 1 level 4 or lower purple Digimon card from your trash without paying the cost.",
                "【相手のターン】[ターンに1回]相手のデジモンが消滅したとき、自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝消滅時，從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【对方的回合】[每回合1次]当对方的数码宝贝被消灭时，可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] Delete this Digimon.",
                "【アタック終了時】このデジモンを消滅させる。",
                "【攻擊結束時】消滅此數碼寶貝。",
                "【攻击结束时】消灭此数码宝贝。",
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
                run: |ctx| on_play_grant_and_token(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_grant_and_token(ctx),
            },
        ),
        // effect_idx 2 = the GRANTED [End of Attack] Delete-this body (ActiveAt::Granted keeps it out
        // of the printed sweeps; it fires only once installed onto an opponent Digimon).
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_delete_self(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 LadyDevimon digivolves over (fires [When Digivolving]) and is a valid dv-card name check.
    static LADY4: CardDef = CardDef {
        number: "T-LADY4",
        name: "レディーデビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    // A plain Lv.4 (no [LadyDevimon] name / [X Antibody] trait — no token).
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A card literally NAMED "X Antibody" (the BT9-109 shape) and carrying NO [X-Antibody] trait —
    // the §2-3-1-2 name read must accept it, a trait read never would.
    static XA_NAMED: CardDef = CardDef {
        number: "T-XANAME",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // The mirror image: carries the [X-Antibody] TRAIT but is named neither [LadyDevimon] nor
    // [X Antibody] — Q1827 says this does NOT satisfy the bracket.
    static XA_TRAIT_ONLY: CardDef = CardDef {
        number: "T-XATRAIT",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static P4: CardDef = CardDef {
        number: "T-P4",
        name: "Purplefour",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.5 top so LadyDevimon's INHERITED box is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static SELFDEL: CardDef = CardDef {
        number: "T-SDEL",
        name: "Selfdeleter",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // REVERT-PROOF: grants the opponent Digimon the granted [End of Attack] Delete body, and (with
    // [LadyDevimon] in dv cards) offers the token. Reverting the grant or the dv-check breaks this.
    #[test]
    fn grants_end_of_attack_and_offers_token() {
        let reg = Registry::new(vec![&CARD, &OPP, &LADY4]);
        let mut g = base_game();
        // LadyDevimon (X Antibody) over a Lv.4 LadyDevimon (so [LadyDevimon] is in its dv cards).
        g.players[0].battle.push(inst(1, &["T-LADY4", "EX7-058"]));
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        // pick the opponent target (iid 2), then gate yes for the token.
        let answers = [Answer::Iids(vec![2]), Answer::Bool(true)];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-058".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_grant_and_token(&ctx).expect("no pause")
        else {
            panic!("expected grant-then-token shape");
        };
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::GrantEffect { targets, source, effect_idx: 2, .. }
                    if targets == &[ctx.game.test_reference(2)] && source == "EX7-058"
            )),
            "the first step grants the [End of Attack] Delete body, got {ops:?}"
        );
        assert!(
            matches!(
                then(&ctx, &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Failed])).expect("no pause"),
                crate::OutcomeData::Sequence(ref ops)
                    if ops.iter().any(|o| matches!(o, crate::OpData::CreateToken { token, count: 1, .. }
                        if token == "EX7-VoleeZerdrucken"))
            ),
            "the Token clause remains independent when the grant is refused"
        );
    }

    // No [LadyDevimon]/[X Antibody] in dv cards → NO token (grant still happens).
    #[test]
    fn no_token_without_ladydevimon_or_x_antibody_in_dv() {
        let reg = Registry::new(vec![&CARD, &OPP, &PLAIN4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-PL4", "EX7-058"])); // dv card is a plain Digimon
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let answers = [Answer::Iids(vec![2])]; // grant target only; no token gate should appear
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-058".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_grant_and_token(&ctx).expect("no pause")
        else {
            panic!("expected grant-then-token shape");
        };
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::GrantEffect { .. }))
        );
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no token without [LadyDevimon]/[X Antibody] in dv cards"
        );
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card whose NAME is [X Antibody] (and which carries no
    // [X-Antibody] trait at all) satisfies the bracket → the token is offered.
    #[test]
    fn x_antibody_named_under_card_offers_token() {
        let reg = Registry::new(vec![&CARD, &OPP, &XA_NAMED]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-XANAME", "EX7-058"]));
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let answers = [Answer::Iids(vec![2]), Answer::Bool(true)];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-058".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { then, .. } =
            on_play_grant_and_token(&ctx).expect("no pause")
        else {
            panic!("expected grant-then-token shape");
        };
        assert!(
            matches!(
                then(&ctx, &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])).expect("no pause"),
                crate::OutcomeData::Sequence(ref ops) if ops.iter().any(|o| matches!(o, crate::OpData::CreateToken { count: 1, .. }))
            ),
            "a card NAMED [X Antibody] satisfies the bracket"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT (named
    // neither [LadyDevimon] nor [X Antibody]) does NOT satisfy the bracket → no token.
    #[test]
    fn x_antibody_trait_only_under_card_offers_no_token() {
        let reg = Registry::new(vec![&CARD, &OPP, &XA_TRAIT_ONLY]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-XATRAIT", "EX7-058"]));
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let answers = [Answer::Iids(vec![2]), Answer::Bool(true)];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-058".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { then, .. } =
            on_play_grant_and_token(&ctx).expect("no pause")
        else {
            panic!("expected grant-then-token shape");
        };
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "the [X-Antibody] TRAIT does not satisfy the [X Antibody] name bracket"
        );
    }

    // With no grant recipient, the independent Token clause still resolves directly.
    #[test]
    fn token_clause_survives_no_grant_recipient() {
        let reg = Registry::new(vec![&CARD, &LADY4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-LADY4", "EX7-058"]));
        let answers = [Answer::Bool(true)];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-058".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        assert!(
            matches!(
                on_play_grant_and_token(&ctx).expect("no pause"),
                crate::OutcomeData::Sequence(ref ops) if ops.iter().any(|o| matches!(o, crate::OpData::CreateToken { count: 1, .. }))
            ),
            "no recipient does not suppress the Token clause"
        );
    }

    // The granted body deletes its host at [End of Attack].
    #[test]
    fn granted_body_deletes_host() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let no: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(2), // the host = the opponent Digimon carrying the grant
            Some("EX7-058".into()),
            0,
            crate::LiveEvent::AttackEnded { attacker: 2 },
            When::EndOfAttack,
            None,
            None,
            None,
            &no,
            0,
        );
        match granted_delete_self(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::Delete {
                        iid: expected_instance_0
                    } if expected_instance_0.eq(&ctx.game.test_reference(2)))),
                "the granted body deletes the host, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Box coverage: effect[1] `[When Digivolving]` driven through `Engine` — the sibling
    // above builds a `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn when_digivolving_grants_through_engine() {
        let reg = Registry::new(vec![
            &CARD,
            &OPP,
            &LADY4,
            &P4,
            &crate::cards::card_ex7_voleezerdrucken::CARD,
        ]);
        let mut g = base_game();
        g.memory = 6;
        // The [LadyDevimon] special line (cost 0) — and it leaves [LadyDevimon] in the dv cards.
        g.players[0].battle.push(inst(1, &["T-LADY4"]));
        g.players[0].battle.push(inst(2, &["T-P4"])); // the attacker (played long ago)
        g.players[0].hand = vec!["EX7-058".into()];
        g.players[0].deck = vec!["T-P4".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into(); 2];
        let mut e = Engine::new(g, &reg);
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            legal_actions(e.committed(), e.registry())
                .expect("board query settles")
                .contains(&action)
        );
        let mut r = e.act(action);
        assert_eq!(r, StepResult::AwaitDecision);
        // Both printed lines accept this source; choose the cost-0 [LadyDevimon] line.
        r = e.answer_choice(Answer::Number(0));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().expect("grant pick").prompt.label.as_ref(),
            Some(GRANT_TARGET_PICK.text())
        );
        r = e.answer_choice(Answer::Iids(vec![20]));
        assert_eq!(r, StepResult::AwaitDecision);
        let token_gate = e.decision().expect("Token gate");
        assert_eq!(token_gate.prompt.label.as_ref(), Some(TOKEN_GATE.text()));
        assert_eq!(token_gate.prompt.intent, PickIntent::OptionalStep);
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| i
                    .installed()
                    .iter()
                    .any(|g| { g.source == "EX7-058" && g.effect_idx == 2 })),
            "the complete grant step installed box 2 before the Token gate"
        );
        r = e.answer_choice(Answer::Bool(false));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("the opponent Digimon carries the grant");
        assert!(
            host.installed()
                .iter()
                .any(|g| g.source == "EX7-058" && g.effect_idx == 2),
            "the granted [End of Attack] box was installed on the recipient"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "EX7-VoleeZerdrucken")),
            "declining the Token gate retains the completed grant without creating a Token"
        );
    }

    // Box coverage: effect[2], the GRANTED `[End of Attack] Delete this Digimon` body,
    // executed inside a real run. `Event::AttackEnded` is subject-keyed to the ATTACKER, so the box
    // fires only when its host attacks — i.e. on the recipient's own turn, after the grant made on
    // the previous turn (installed here directly; the install path is covered by the two tests
    // above).
    #[test]
    fn granted_end_of_attack_deletes_host_through_engine() {
        let reg = Registry::new(vec![&CARD, &OPP, &P4]);
        let mut g = base_game();
        g.turn = 1; // the recipient's own turn
        g.memory = -3;
        g.players[0].security = vec!["T-P4".into(); 2];
        let mut host = inst(20, &["T-OPP"]);
        host.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            source: "EX7-058".into(),
            effect_idx: 2,
            expires: crate::DurationData::ThisTurn,
            granter: Some(0),
            granted_source: None,
        });
        g.players[1].battle.push(host);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 20),
            "the granted [End of Attack] body deleted its host"
        );
    }

    // Box coverage: effect[0] `[On Play]` — the separate box sharing the same body.
    #[test]
    fn on_play_grants_end_of_attack_body() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.memory = 10; // play cost 8 → 2 left
        g.players[0].hand = vec!["EX7-058".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        // Played from hand ⇒ no digivolution cards ⇒ the token clause is skipped entirely.
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        let host = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("the opponent Digimon is still there");
        assert!(
            host.installed()
                .iter()
                .any(|g| g.source == "EX7-058" && g.effect_idx == 2),
            "[On Play] installed the granted [End of Attack] box"
        );
        assert_eq!(c.memory, 10 - 8, "the play cost was paid");
    }

    // Inherited [Opponent's Turn]: an OPPONENT's Digimon is deleted on the opponent's turn → you may
    // play a Lv.4-or-lower purple Digimon from your trash for free.
    #[test]
    fn inherited_plays_le4_purple_on_opp_digimon_deleted() {
        let reg = Registry::new(vec![&CARD, &TOP, &P4, &SELFDEL]);
        let mut g = base_game();
        g.turn = 1; // opponent's turn
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX7-058", "T-TOP"])); // LadyDevimon buried under a Lv.5 top
        g.players[0].trash = vec!["T-P4".into()];
        g.players[1].battle.push(inst(20, &["T-P4"])); // the opponent Digimon to be deleted
        g.players[1].battle.push(inst(21, &["T-SDEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P4")),
            "the Lv.4 purple was played from trash for free on the opp-Digimon deletion"
        );
    }
}
