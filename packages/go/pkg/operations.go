package quanttide_consult

import "context"

// Resolve 按 Target 查仓储，找到唯一一条方案或给出分类错误。
func Resolve(
	ctx context.Context,
	repository SolutionRepository,
	target Target,
) (Solution, ApplicationError) {
	if target.Kind == TargetID {
		solution, err := repository.Get(ctx, target.Value)
		if err != nil {
			return Solution{}, ConvertRepositoryError(err)
		}
		if solution == nil {
			return Solution{}, &NotFoundError{Target: target.Value}
		}
		return *solution, nil
	}

	solutions, err := repository.List(ctx, "")
	if err != nil {
		return Solution{}, ConvertRepositoryError(err)
	}
	var found Solution
	count := 0
	for _, solution := range solutions {
		if solution.Name == target.Value {
			found = solution
			count++
		}
	}
	switch count {
	case 0:
		return Solution{}, &NotFoundError{Target: target.Value}
	case 1:
		return found, nil
	default:
		return Solution{}, &AmbiguousError{Name: target.Value, Count: count}
	}
}

// Create 校验新建输入后经仓储写入，返回权威数据面生成的完整方案。
func Create(
	ctx context.Context,
	repository SolutionRepository,
	solution Solution,
) (Solution, ApplicationError) {
	if err := solution.validateForCreate(); err != nil {
		return Solution{}, &ValidationFailure{Err: err}
	}
	created, err := repository.Create(ctx, solution)
	if err != nil {
		return Solution{}, ConvertRepositoryError(err)
	}
	return created, nil
}

// Update 以目标 id 覆盖入参 id 后完整校验，再经仓储整条替换。
func Update(
	ctx context.Context,
	repository SolutionRepository,
	id string,
	solution Solution,
) (Solution, ApplicationError) {
	solution.ID = id
	if err := solution.validate(); err != nil {
		return Solution{}, &ValidationFailure{Err: err}
	}
	updated, err := repository.Update(ctx, id, solution)
	if err != nil {
		return Solution{}, ConvertRepositoryError(err)
	}
	return updated, nil
}

// Delete 按已解析出的方案 id 删除这一条。
func Delete(
	ctx context.Context,
	repository SolutionRepository,
	id string,
) ApplicationError {
	if err := repository.Delete(ctx, id); err != nil {
		return ConvertRepositoryError(err)
	}
	return nil
}
