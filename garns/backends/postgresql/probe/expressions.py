"""Disposable SQL expression visitor. Unsupported semantics fail explicitly."""
from decimal import Decimal
from ....resolved_graph import ExpressionVisitor
from ....cst import boolean_chain, reference_spine, CSTError
from .ddl import ProbeUnsupported, quote


class SQLExpressionVisitor(ExpressionVisitor):
    def __init__(self, names=None, validation_input=None, parameters=None, active=()):
        self.names = names or {}
        self.validation_input = validation_input
        self.parameters = parameters or {}
        self.active = active

    def visit_literal(self, expression):
        value = expression.value
        if value is None:
            return 'NULL'
        if type(value) is bool:
            return 'TRUE' if value else 'FALSE'
        if isinstance(value, (int, Decimal)):
            return str(value) + '::numeric'
        if isinstance(value, str):
            if chr(0) in value:
                raise ProbeUnsupported('PostgreSQL text cannot contain NUL')
            return "E'" + value.replace(chr(92), chr(92)*2).replace("'", "''") + "'"
        raise ProbeUnsupported('unsupported literal')

    def visit_validation_input(self, expression):
        if self.validation_input is None:
            raise ProbeUnsupported('validation input needs an explicit column mapping')
        return quote(self.validation_input)

    def visit_name(self, expression):
        declaration = expression.referenced_declaration
        if declaration.identity in self.parameters:
            return self.parameters[declaration.identity]
        if declaration.identity not in self.names:
            raise ProbeUnsupported('no SQL name mapping for ' + declaration.name)
        return quote(self.names[declaration.identity])

    def visit_call(self, expression):
        callee = expression.callee
        args = expression.arguments
        if any(label is not None for label, _ in args):
            raise ProbeUnsupported('named call arguments are not admitted by this probe')
        values = [arg.accept(self) for _, arg in args]
        if callee.implementation_kind == 'builtin':
            if callee.name == 'length' and len(values) == 1:
                # Restrict this rule to text, not collections or bytes.
                argument_type = args[0][1].result_type
                if argument_type is None or argument_type.name != 'Text':
                    raise ProbeUnsupported('length lowering currently requires Text')
                return 'char_length(' + values[0] + ')'
            raise ProbeUnsupported('unsupported builtin ' + callee.name)
        if callee.implementation_kind != 'garns' or callee.kind != 'predicate':
            raise ProbeUnsupported('callee requires an application implementation or explicit SQL mapping')
        if callee.identity in self.active:
            raise ProbeUnsupported('recursive predicate lowering is not supported')
        params = callee.parameters
        if len(params) != len(values):
            raise ProbeUnsupported('call argument count differs from predicate parameters')
        visitor = SQLExpressionVisitor(self.names, self.validation_input,
                    dict(zip((p.identity for p in params), values)), self.active + (callee.identity,))
        return '(' + callee.body.accept(visitor) + ')'

    def boolean_expression(self, expression):
        """Lower flat authored operand/operator views, grouping AND before OR."""
        try:
            operands, operators = boolean_chain(expression.syntax)
        except CSTError as error:
            raise ProbeUnsupported(str(error)) from error
        if any(operator not in {'and', 'or'} for operator in operators):
            raise ProbeUnsupported('unsupported Boolean operator')
        parts = expression.children
        if len(parts) != 2*len(operators)+1 or any(
                operator.syntax_kind != 'boolean_operator' for operator in parts[1::2]):
            raise ProbeUnsupported('malformed Boolean expression views')
        views = parts[::2]
        if len(views) != len(operands):
            raise ProbeUnsupported('Boolean syntax and expression views differ')
        values = [operand.accept(self) for operand in views]
        conjunctions = []
        current = values[0]
        for operator, value in zip(operators, values[1:]):
            if operator == 'and':
                current = '(' + current + ' AND ' + value + ')'
            else:
                conjunctions.append(current)
                current = value
        conjunctions.append(current)
        result = conjunctions[0]
        for value in conjunctions[1:]:
            result = '(' + result + ' OR ' + value + ')'
        return result

    def visit_expression(self, expression):
        kind, parts = expression.syntax_kind, expression.children
        if kind in {'boolean_sequence', 'argument_boolean'}:
            return self.boolean_expression(expression)
        if kind in {'path', 'postfix'}:
            try:
                view = reference_spine(expression.syntax)
            except CSTError as error:
                raise ProbeUnsupported(str(error)) from error
            if view is None or len(view.steps) != 1 or view.steps[0].kind != 'call':
                raise ProbeUnsupported('member/index/chained postfix lowering is not supported')
            if len(parts) == 2 and hasattr(parts[1], 'callee'):
                return parts[1].accept(self)
            raise ProbeUnsupported('member/index/chained postfix lowering is not supported')
        if kind in {'grouped', 'argument'} and len(parts) == 1:
            return '(' + parts[0].accept(self) + ')'
        if kind in {'negate', 'not_expr'} and len(parts) == 1:
            return '(' + ('-' if kind == 'negate' else 'NOT ') + parts[0].accept(self) + ')'
        allowed = {'sum': {'+', '-'}, 'product': {'*'},
                   'comparison': {'=', '==', '!=', '<>', '<', '<=', '>', '>='},
                   'plain_and': {'and'}, 'plain_or': {'or'}}
        if kind not in allowed:
            raise ProbeUnsupported('unsupported expression syntax ' + kind)
        operators = [n['text'] for n in expression.syntax.get('children', ()) if 'token' in n]
        if len(operators) != len(parts)-1 or any(op not in allowed[kind] for op in operators):
            raise ProbeUnsupported('unsupported operators or expression structure')
        if kind == 'comparison' and len(parts) != 2:
            raise ProbeUnsupported('chained comparisons require a separate lowering rule')
        operators = [{'==': '=', '!=': '<>', 'and': 'AND', 'or': 'OR'}.get(op, op) for op in operators]
        values = [part.accept(self) for part in parts]
        result = values[0]
        for op, value in zip(operators, values[1:]):
            result = '(' + result + ' ' + op + ' ' + value + ')'
        return result


def lower_expression(expression, *, names=None, validation_input=None):
    return expression.accept(SQLExpressionVisitor(names, validation_input))
