// The paginated data table the rebuilt export uses (a PaginatedDataTable2 from data_table_2),
// with the parameters PaginatedDataTableCodeGen writes (0x464bc0). Written for the rebuild.
import 'dart:math' as math;

import 'package:data_table_2/data_table_2.dart';
import 'package:flutter/material.dart';

export 'package:data_table_2/data_table_2.dart' show DataColumn2;

typedef ColumnsBuilder<T> = List<DataColumn> Function(void Function(int, bool) onSortChanged);
typedef DataRowBuilder<T> = DataRow? Function(T item, int index, bool selected, void Function(bool?)? onSelectChanged);

/// The table's rows, selection, sorting and paging.
class FullDataTableController<T> extends DataTableSource {
  FullDataTableController();

  final PaginatorController paginatorController = PaginatorController();
  final Set<int> selectedRows = {};
  List<T> data = [];
  int? numRows;
  int rowsPerPage = PaginatedDataTable.defaultRowsPerPage;
  int? sortColumnIndex;
  bool sortAscending = true;
  bool selectable = false;
  DataRowBuilder<T>? _dataRowBuilder;

  void _update(List<T> newData, DataRowBuilder<T> builder, int? rows, bool canSelect) {
    data = newData;
    _dataRowBuilder = builder;
    numRows = rows;
    selectable = canSelect;
    selectedRows.removeWhere((index) => index >= data.length);
  }

  void _select(int index, bool? selected) {
    if (selected ?? false) {
      selectedRows.add(index);
    } else {
      selectedRows.remove(index);
    }
    notifyListeners();
  }

  /// Sorts by a column, as the Data Table action's Update Sorting does.
  void updateSort({required int columnIndex, required bool ascending}) {
    sortColumnIndex = columnIndex;
    sortAscending = ascending;
    notifyListeners();
  }

  @override
  DataRow? getRow(int index) {
    if (index >= data.length) {
      return null;
    }
    return _dataRowBuilder?.call(
      data[index],
      index,
      selectedRows.contains(index),
      selectable ? (selected) => _select(index, selected) : null,
    );
  }

  @override
  bool get isRowCountApproximate => false;

  @override
  int get rowCount => numRows ?? data.length;

  @override
  int get selectedRowCount => selectedRows.length;
}

class FullDataTable<T> extends StatefulWidget {
  const FullDataTable({
    super.key,
    required this.controller,
    required this.data,
    this.numRows,
    required this.columnsBuilder,
    required this.dataRowBuilder,
    this.emptyBuilder,
    this.onPageChanged,
    this.onSortChanged,
    this.onRowsPerPageChanged,
    this.paginated = true,
    this.selectable = false,
    this.hidePaginator = false,
    this.showFirstLastButtons = false,
    this.width,
    this.height,
    this.minWidth,
    this.headingRowHeight = 56.0,
    this.dataRowHeight = 48.0,
    this.columnSpacing = 20.0,
    this.headingRowColor,
    this.sortIconColor,
    this.borderRadius,
    this.addHorizontalDivider = true,
    this.addTopAndBottomDivider = false,
    this.hideDefaultHorizontalDivider = false,
    this.horizontalDividerColor,
    this.horizontalDividerThickness,
    this.addVerticalDivider = false,
    this.verticalDividerColor,
    this.verticalDividerThickness,
    this.checkboxUnselectedFillColor,
    this.checkboxSelectedFillColor,
    this.checkboxCheckColor,
    this.checkboxUnselectedBorderColor,
    this.checkboxSelectedBorderColor,
  });

  final FullDataTableController<T> controller;
  final List<T> data;
  final int? numRows;
  final ColumnsBuilder<T> columnsBuilder;
  final DataRowBuilder<T> dataRowBuilder;
  final Widget Function()? emptyBuilder;
  final void Function(int rowIndex)? onPageChanged;
  final void Function(int columnIndex, bool ascending)? onSortChanged;
  final void Function(int rowsPerPage)? onRowsPerPageChanged;
  final bool paginated;
  final bool selectable;
  final bool hidePaginator;
  final bool showFirstLastButtons;
  final double? width;
  final double? height;
  final double? minWidth;
  final double headingRowHeight;
  final double dataRowHeight;
  final double columnSpacing;
  final Color? headingRowColor;
  final Color? sortIconColor;
  final BorderRadius? borderRadius;
  final bool addHorizontalDivider;
  final bool addTopAndBottomDivider;
  final bool hideDefaultHorizontalDivider;
  final Color? horizontalDividerColor;
  final double? horizontalDividerThickness;
  final bool addVerticalDivider;
  final Color? verticalDividerColor;
  final double? verticalDividerThickness;
  final Color? checkboxUnselectedFillColor;
  final Color? checkboxSelectedFillColor;
  final Color? checkboxCheckColor;
  final Color? checkboxUnselectedBorderColor;
  final Color? checkboxSelectedBorderColor;

  @override
  State<FullDataTable<T>> createState() => _FullDataTableState<T>();
}

class _FullDataTableState<T> extends State<FullDataTable<T>> {
  FullDataTableController<T> get controller => widget.controller;

  void _onSortChanged(int columnIndex, bool ascending) {
    setState(() {
      controller.sortColumnIndex = columnIndex;
      controller.sortAscending = ascending;
    });
    widget.onSortChanged?.call(columnIndex, ascending);
  }

  @override
  Widget build(BuildContext context) {
    controller._update(widget.data, widget.dataRowBuilder, widget.numRows, widget.selectable);
    final horizontal = widget.addHorizontalDivider
        ? BorderSide(color: widget.horizontalDividerColor ?? Theme.of(context).dividerColor, width: widget.horizontalDividerThickness ?? 1.0)
        : BorderSide.none;
    final vertical = widget.addVerticalDivider
        ? BorderSide(color: widget.verticalDividerColor ?? Theme.of(context).dividerColor, width: widget.verticalDividerThickness ?? 1.0)
        : BorderSide.none;
    final checkboxTheme = CheckboxThemeData(
      fillColor: WidgetStateProperty.resolveWith(
        (states) => states.contains(WidgetState.selected) ? widget.checkboxSelectedFillColor : widget.checkboxUnselectedFillColor,
      ),
      checkColor: WidgetStatePropertyAll(widget.checkboxCheckColor),
      side: WidgetStateBorderSide.resolveWith(
        (states) => BorderSide(
          width: 2.0,
          color: (states.contains(WidgetState.selected) ? widget.checkboxSelectedBorderColor : widget.checkboxUnselectedBorderColor) ??
              Colors.transparent,
        ),
      ),
    );
    final rowsPerPage = widget.paginated ? controller.rowsPerPage : math.max(1, controller.rowCount);
    final table = PaginatedDataTable2(
      source: controller,
      controller: controller.paginatorController,
      columns: widget.columnsBuilder(_onSortChanged),
      empty: widget.emptyBuilder?.call(),
      sortColumnIndex: controller.sortColumnIndex,
      sortAscending: controller.sortAscending,
      // data_table_2 2.5.10 (the original's pin) has no sortArrowIconColor: the arrow is built.
      sortArrowBuilder: widget.sortIconColor == null
          ? null
          : (ascending, sorted) => sorted
              ? Icon(ascending ? Icons.arrow_upward : Icons.arrow_downward, size: 16.0, color: widget.sortIconColor)
              : const SizedBox.shrink(),
      showCheckboxColumn: widget.selectable,
      showFirstLastButtons: widget.showFirstLastButtons,
      hidePaginator: !widget.paginated || widget.hidePaginator,
      rowsPerPage: rowsPerPage,
      onPageChanged: widget.onPageChanged,
      // Not paginated, all the rows are one page (not one of availableRowsPerPage, which PaginatedDataTable2 asserts
      // while this callback is set) and the paginator is hidden: no callback.
      onRowsPerPageChanged: widget.paginated
          ? (value) {
              if (value == null) return;
              setState(() => controller.rowsPerPage = value);
              widget.onRowsPerPageChanged?.call(value);
            }
          : null,
      minWidth: widget.minWidth,
      headingRowHeight: widget.headingRowHeight,
      dataRowHeight: widget.dataRowHeight,
      columnSpacing: widget.columnSpacing,
      headingRowColor: WidgetStatePropertyAll(widget.headingRowColor),
      headingCheckboxTheme: checkboxTheme,
      datarowCheckboxTheme: checkboxTheme,
      dividerThickness: widget.hideDefaultHorizontalDivider ? 0.0 : null,
      border: TableBorder(
        horizontalInside: horizontal,
        verticalInside: vertical,
        top: widget.addTopAndBottomDivider ? horizontal : BorderSide.none,
        bottom: widget.addTopAndBottomDivider ? horizontal : BorderSide.none,
      ),
      wrapInCard: false,
      renderEmptyRowsInTheEnd: false,
    );
    return ClipRRect(
      borderRadius: widget.borderRadius ?? BorderRadius.zero,
      child: SizedBox(width: widget.width, height: widget.height, child: table),
    );
  }
}

class FullDataTableSource extends DataTableSource {
  FullDataTableSource({required this.rows, required this.cells, this.rowColor, this.alternateRowColor});
  final int rows;
  final List<Widget> Function(int index) cells;
  final Color? rowColor;
  final Color? alternateRowColor;

  @override
  DataRow? getRow(int i) => DataRow(
        color: WidgetStatePropertyAll(i.isOdd && alternateRowColor != null ? alternateRowColor : rowColor),
        cells: cells(i).map(DataCell.new).toList(),
      );
  @override
  bool get isRowCountApproximate => false;
  @override
  int get rowCount => rows;
  @override
  int get selectedRowCount => 0;
}
